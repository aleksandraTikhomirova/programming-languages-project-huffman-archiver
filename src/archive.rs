use crate::bits::BitWriter;
use crate::huffman::{build_codes, build_tree, count_frequencies};

pub const MAGIC: &[u8; 4] = b"HAF1";
pub const HEADER_SIZE: usize = 4 + 256 * 8;

///HAF1, затем 256 частот u64 little-endian, затем биты Хаффмана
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
