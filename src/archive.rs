use crate::bits::BitWriter;
use crate::huffman::{build_codes, build_tree, count_frequencies};

pub const MAGIC: &[u8; 4] = b"HAF1";
pub const HEADER_SIZE: usize = 4 + 256 * 8;

///HAF1, затем 256 частот u64 little-endian, затем биты Хаффмана.
pub fn compress(data: &[u8]) -> Result<Vec<u8>, String> {
    let frequencies = count_frequencies(data);
    let tree = build_tree(&frequencies)?;
    let codes = build_codes(tree.as_ref());
    let mut writer = BitWriter::new();
    for &byte in data {
        writer.write_bits(&codes[byte as usize]);
    }
    let mut archive = Vec::new();
    archive.extend_from_slice(MAGIC);
    for frequency in frequencies {
        archive.extend_from_slice(&frequency.to_le_bytes());
    }
    archive.extend(writer.into_bytes());
    Ok(archive)
}

///Проверяет заголовок и восстанавливает исходные байты.
pub fn decompress(archive: &[u8]) -> Result<Vec<u8>, String> {
    use crate::bits::BitReader;
    use crate::huffman::Node;

    if archive.len() < HEADER_SIZE || &archive[..4] != MAGIC {
        return Err("Повреждён заголовок или неизвестная версия HAF".into());
    }
    let mut frequencies = [0u64; 256];
    for (index, frequency) in frequencies.iter_mut().enumerate() {
        let start = 4 + index * 8;
        let mut bytes = [0; 8];
        bytes.copy_from_slice(&archive[start..start + 8]);
        *frequency = u64::from_le_bytes(bytes);
    }
    let size = frequencies.iter().try_fold(0u64, |sum, &frequency| {
        sum.checked_add(frequency).ok_or("Переполнение размера")
    })?;
    let tree = build_tree(&frequencies)?;
    let codes = build_codes(tree.as_ref());
    let bit_count = frequencies
        .iter()
        .zip(&codes)
        .try_fold(0u64, |sum, (&frequency, code)| {
            let bits = frequency
                .checked_mul(code.len() as u64)
                .ok_or("Переполнение числа битов")?;
            sum.checked_add(bits).ok_or("Переполнение числа битов")
        })?;
    let payload = &archive[HEADER_SIZE..];
    let expected_bytes = bit_count / 8 + u64::from(bit_count % 8 != 0);
    if payload.len() as u64 != expected_bytes {
        return Err("Неверная длина сжатых данных".into());
    }
    let size = usize::try_from(size).map_err(|_| "Файл слишком большой")?;
    let mut restored = Vec::new();
    restored
        .try_reserve_exact(size)
        .map_err(|_| "Недостаточно памяти для распаковки")?;
    let mut reader = BitReader::new(payload);
    let mut actual = [0u64; 256];
    let mut consumed = 0u64;
    if let Some(root) = tree.as_ref() {
        for _ in 0..size {
            let mut node = root;
            if matches!(root, Node::Leaf(_)) {
                if reader.read_bit() != Some(false) {
                    return Err("Неверный код единственного символа".into());
                }
                consumed += 1;
            }
            while let Node::Branch { left, right } = node {
                let bit = reader.read_bit().ok_or("Оборванный код Хаффмана")?;
                consumed += 1;
                node = if bit { right } else { left };
            }
            if let Node::Leaf(byte) = node {
                restored.push(*byte);
                actual[*byte as usize] += 1;
            }
        }
    }
    if consumed != bit_count || actual != frequencies {
        return Err("Данные не соответствуют таблице частот".into());
    }
    while let Some(bit) = reader.read_bit() {
        if bit {
            return Err("Ненулевые биты дополнения".into());
        }
    }
    Ok(restored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_archive_contains_only_header() {
        let archive = compress(b"").unwrap();
        assert_eq!(archive.len(), HEADER_SIZE);
        assert_eq!(&archive[..4], MAGIC);
        assert!(archive[4..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn writes_frequencies_and_known_payload() {
        let archive = compress(b"banana").unwrap();
        let offset = 4 + usize::from(b'a') * 8;
        assert_eq!(&archive[offset..offset + 8], &3u64.to_le_bytes());
        assert_eq!(&archive[HEADER_SIZE..], &[0b10011011, 0]);
    }
}
