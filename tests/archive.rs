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
