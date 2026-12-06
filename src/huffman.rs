///Частота каждого из 256 возможных значений байта
pub type Frequencies = [u64; 256];
///Код каждого байта: false - 0, true - 1
///Для отсутствующих в файле байтов код остаётся пустым
pub type Codes = [Vec<bool>; 256];

#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    Leaf(u8),
    Branch { left: Box<Node>, right: Box<Node> },
}

struct WeightedNode {
    frequency: u64,
    min_byte: u8,
    node: Node,
}

pub fn count_frequencies(data: &[u8]) -> Frequencies {
    let mut frequencies = [0; 256];
    for &byte in data {
        frequencies[byte as usize] += 1;
    }
    frequencies
}

///Пустая таблица даёт None. Переполнение суммы означает неверную таблицу
pub fn build_tree(frequencies: &Frequencies) -> Result<Option<Node>, &'static str> {
    let mut nodes = Vec::new();
    for (byte, &frequency) in frequencies.iter().enumerate() {
        if frequency > 0 {
            nodes.push(WeightedNode {
                frequency,
                min_byte: byte as u8,
                node: Node::Leaf(byte as u8),
            });
        }
    }

    while nodes.len() > 1 {
        //При равных частотах выбираем узел с меньшим байтом в поддереве
        //Это позволяет восстановить точно такое же дерево при распаковке
        nodes.sort_by_key(|node| (node.frequency, node.min_byte));
        let left = nodes.remove(0);
        let right = nodes.remove(0);
        let frequency = left
            .frequency
            .checked_add(right.frequency)
            .ok_or("Сумма частот превышает допустимый размер файла")?;

        nodes.push(WeightedNode {
            frequency,
            min_byte: left.min_byte.min(right.min_byte),
            node: Node::Branch {
                left: Box::new(left.node),
                right: Box::new(right.node),
            },
        });
    }

    Ok(nodes.pop().map(|node| node.node))
}

pub fn build_codes(tree: Option<&Node>) -> Codes {
    let mut codes = std::array::from_fn(|_| Vec::new());
    if let Some(root) = tree {
        fill_codes(root, &mut Vec::new(), &mut codes);
    }
    codes
}

fn fill_codes(node: &Node, path: &mut Vec<bool>, codes: &mut Codes) {
    match node {
        Node::Leaf(byte) => {
            //Для файла с одним видом байта используем однобитный код 0
            codes[*byte as usize] = if path.is_empty() {
                vec![false]
            } else {
                path.clone()
            };
        }
        Node::Branch { left, right } => {
            path.push(false);
            fill_codes(left, path, codes);
            path.pop();

            path.push(true);
            fill_codes(right, path, codes);
            path.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes_for(data: &[u8]) -> Codes {
        let tree = build_tree(&count_frequencies(data)).unwrap();
        build_codes(tree.as_ref())
    }

    #[test]
    fn counts_binary_bytes() {
        let frequencies = count_frequencies(&[0, 255, 0, 128, 255, 0]);
        assert_eq!(frequencies[0], 3);
        assert_eq!(frequencies[255], 2);
        assert_eq!(frequencies[128], 1);
        assert_eq!(frequencies.iter().sum::<u64>(), 6);
    }

    #[test]
    fn empty_input_has_no_tree_or_codes() {
        let tree = build_tree(&count_frequencies(b"")).unwrap();
        assert_eq!(tree, None);
        assert!(build_codes(tree.as_ref()).iter().all(Vec::is_empty));
    }

    #[test]
    fn single_symbol_has_one_zero_bit() {
        let codes = codes_for(b"aaaaa");
        assert_eq!(codes[b'a' as usize], vec![false]);
        assert!(codes[b'b' as usize].is_empty());
    }

    #[test]
    fn frequent_symbol_gets_shorter_code() {
        let codes = codes_for(b"aaaaaabbc");
        assert_eq!(codes[b'a' as usize].len(), 1);
        assert_eq!(codes[b'b' as usize].len(), 2);
        assert_eq!(codes[b'c' as usize].len(), 2);
    }

    #[test]
    fn equal_frequencies_have_predictable_codes() {
        let codes = codes_for(b"abcd");
        assert_eq!(codes[b'a' as usize], vec![false, false]);
        assert_eq!(codes[b'b' as usize], vec![false, true]);
        assert_eq!(codes[b'c' as usize], vec![true, false]);
        assert_eq!(codes[b'd' as usize], vec![true, true]);
        assert_eq!(codes, codes_for(b"dcba"));
    }

    #[test]
    fn codes_are_prefix_free() {
        let codes = codes_for(b"aabbbccccdddddeeeeeefffffff");
        let used: Vec<_> = codes.iter().filter(|code| !code.is_empty()).collect();
        for (index, first) in used.iter().enumerate() {
            for (other_index, second) in used.iter().enumerate() {
                if index != other_index {
                    assert!(!second.starts_with(first));
                }
            }
        }
    }

    #[test]
    fn supports_all_byte_values() {
        let data: Vec<u8> = (0..=255).collect();
        let codes = codes_for(&data);
        assert!(codes.iter().all(|code| code.len() == 8));
        let mut unique = codes.to_vec();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), 256);
    }

    #[test]
    fn rejects_frequency_sum_overflow() {
        let mut frequencies = [0; 256];
        frequencies[0] = u64::MAX;
        frequencies[1] = 1;
        assert!(build_tree(&frequencies).is_err());
    }
}
