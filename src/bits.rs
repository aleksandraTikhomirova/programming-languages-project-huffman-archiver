///Записывает биты от старшего к младшему внутри каждого байта
#[derive(Default)]
pub struct BitWriter {
    bytes: Vec<u8>,
    used_bits: u8,
}

impl BitWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write_bit(&mut self, bit: bool) {
        if self.used_bits == 0 {
            self.bytes.push(0);
        }

        if bit {
            let last = self.bytes.len() - 1;
            self.bytes[last] |= 1 << (7 - self.used_bits);
        }

        self.used_bits = (self.used_bits + 1) % 8;
    }

    pub fn write_bits(&mut self, bits: &[bool]) {
        for &bit in bits {
            self.write_bit(bit);
        }
    }

    ///Возвращает байты. Незанятые младшие биты последнего байта равны нулю
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

///Читает биты от старшего к младшему, включая нулевое дополнение
///Количество полезных данных определяет вызывающий код по заголовку архива
pub struct BitReader<'a> {
    bytes: &'a [u8],
    byte_index: usize,
    bit_index: u8,
}

impl<'a> BitReader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            byte_index: 0,
            bit_index: 0,
        }
    }

    ///Возвращает None, когда все биты входных байтов прочитаны
    pub fn read_bit(&mut self) -> Option<bool> {
        let byte = *self.bytes.get(self.byte_index)?;
        let bit = byte & (1 << (7 - self.bit_index)) != 0;

        self.bit_index += 1;
        if self.bit_index == 8 {
            self.bit_index = 0;
            self.byte_index += 1;
        }

        Some(bit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::huffman::{build_codes, build_tree, count_frequencies, Node};

    #[test]
    fn empty_writer_produces_no_bytes() {
        assert!(BitWriter::new().into_bytes().is_empty());
    }

    #[test]
    fn writes_bits_from_most_significant_to_least_significant() {
        let mut writer = BitWriter::new();
        writer.write_bits(&[true, false, true, true, false, false, true, false]);
        assert_eq!(writer.into_bytes(), vec![0b10110010]);
    }

    #[test]
    fn pads_incomplete_byte_with_zeros() {
        let mut writer = BitWriter::new();
        writer.write_bits(&[true, false, true]);
        assert_eq!(writer.into_bytes(), vec![0b10100000]);
    }

    #[test]
    fn writes_across_byte_boundary() {
        let mut writer = BitWriter::new();
        writer.write_bits(&[true; 8]);
        writer.write_bit(false);
        writer.write_bit(true);
        assert_eq!(writer.into_bytes(), vec![0xff, 0b01000000]);
    }

    #[test]
    fn empty_reader_stays_at_end() {
        let mut reader = BitReader::new(&[]);
        assert_eq!(reader.read_bit(), None);
        assert_eq!(reader.read_bit(), None);
    }

    #[test]
    fn reads_known_bytes_and_stops() {
        let mut reader = BitReader::new(&[0b10110010, 0b01000000]);
        let expected = [
            true, false, true, true, false, false, true, false, false, true, false, false, false,
            false, false, false,
        ];
        for bit in expected {
            assert_eq!(reader.read_bit(), Some(bit));
        }
        assert_eq!(reader.read_bit(), None);
        assert_eq!(reader.read_bit(), None);
    }

    #[test]
    fn round_trip_for_every_possible_byte() {
        for byte in 0..=255u8 {
            let mut writer = BitWriter::new();
            for shift in (0..8).rev() {
                writer.write_bit(byte & (1 << shift) != 0);
            }
            let packed = writer.into_bytes();
            assert_eq!(packed, vec![byte]);

            let mut reader = BitReader::new(&packed);
            for shift in (0..8).rev() {
                assert_eq!(reader.read_bit(), Some(byte & (1 << shift) != 0));
            }
            assert_eq!(reader.read_bit(), None);
        }
    }

    #[test]
    fn packs_huffman_codes_and_restores_original_data() {
        let original = b"banana";
        let tree = build_tree(&count_frequencies(original)).unwrap().unwrap();
        let codes = build_codes(Some(&tree));
        let mut writer = BitWriter::new();
        for &byte in original {
            writer.write_bits(&codes[byte as usize]);
        }
        let packed = writer.into_bytes();
        //a = 0, b = 10, n = 11: banana = 100110110 (9 полезных битов)
        assert_eq!(packed, vec![0b10011011, 0b00000000]);

        let mut reader = BitReader::new(&packed);
        let mut restored = Vec::new();
        for _ in 0..original.len() {
            let mut node = &tree;
            while let Node::Branch { left, right } = node {
                node = if reader.read_bit().unwrap() {
                    right
                } else {
                    left
                };
            }
            if let Node::Leaf(byte) = node {
                restored.push(*byte);
            }
        }
        assert_eq!(restored, original);
        //Оставшиеся 7 битов — дополнение до целого байта
        for _ in 0..7 {
            assert_eq!(reader.read_bit(), Some(false));
        }
        assert_eq!(reader.read_bit(), None);
    }
}
