use haf::archive::{compress, decompress};

#[test]
fn restores_text_and_binary_data() {
    for data in [
        b"".as_slice(),
        b"aaaaaaa",
        b"banana",
        "Привет, мир!".as_bytes(),
    ] {
        assert_eq!(decompress(&compress(data).unwrap()).unwrap(), data);
    }
    let data: Vec<u8> = (0..=255).cycle().take(4096).collect();
    assert_eq!(decompress(&compress(&data).unwrap()).unwrap(), data);
}

#[test]
fn rejects_broken_header_and_truncated_payload() {
    assert!(decompress(b"not an archive").is_err());
    let mut archive = compress(b"banana").unwrap();
    archive.pop();
    assert!(decompress(&archive).is_err());
}

#[test]
fn rejects_extra_data_and_bad_padding() {
    let archive = compress(b"aaa").unwrap();
    let mut extra = archive.clone();
    extra.push(0);
    assert!(decompress(&extra).is_err());
    let mut padding = archive;
    *padding.last_mut().unwrap() |= 1;
    assert!(decompress(&padding).is_err());
}

#[test]
fn rejects_wrong_version_and_overflow() {
    let mut archive = compress(b"").unwrap();
    archive[3] = b'2';
    assert!(decompress(&archive).is_err());
    archive[3] = b'1';
    archive[4..12].copy_from_slice(&u64::MAX.to_le_bytes());
    archive[12..20].copy_from_slice(&1u64.to_le_bytes());
    assert!(decompress(&archive).is_err());
}

#[test]
fn rejects_invalid_single_symbol_code() {
    let mut archive = compress(b"aaaa").unwrap();
    *archive.last_mut().unwrap() |= 0x80;
    assert!(decompress(&archive).is_err());
}

#[test]
fn round_trip_for_different_lengths_and_distributions() {
    let mut state = 1234567u32;
    for length in [1, 7, 8, 9, 255, 256, 257, 8192] {
        let data: Vec<u8> = (0..length)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 24) as u8
            })
            .collect();
        assert_eq!(decompress(&compress(&data).unwrap()).unwrap(), data);
    }
}

#[test]
fn compresses_large_repeated_data() {
    let data = vec![b'A'; 100_000];
    let archive = compress(&data).unwrap();

    assert!(archive.len() < data.len());
    assert_eq!(decompress(&archive).unwrap(), data);
}
