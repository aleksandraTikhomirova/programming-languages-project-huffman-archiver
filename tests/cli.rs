use std::fs;
use std::process::Command;

#[test]
fn cli_round_trip_and_existing_file_protection() {
    let directory = std::env::temp_dir().join(format!(
        "haf-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let input = directory.join("input.bin");
    let archive = directory.join("output.haf");
    let restored = directory.join("restored.bin");
    let data: Vec<u8> = (0..=255).cycle().take(2048).collect();
    fs::write(&input, &data).unwrap();
    let run = |command: &str, from: &std::path::Path, to: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_haf"))
            .arg(command)
            .arg(from)
            .arg(to)
            .output()
            .unwrap()
    };
    let compressed = run("compress", &input, &archive);
    assert!(compressed.status.success(), "{:?}", compressed);
    let decompressed = run("decompress", &archive, &restored);
    assert!(decompressed.status.success(), "{:?}", decompressed);
    assert_eq!(fs::read(&restored).unwrap(), data);
    assert!(!run("decompress", &archive, &input).status.success());
    assert_eq!(fs::read(&input).unwrap(), data);
    fs::write(&archive, b"broken").unwrap();
    fs::remove_file(&restored).unwrap();
    assert!(!run("decompress", &archive, &restored).status.success());
    assert!(!restored.exists());
    fs::remove_dir_all(&directory).unwrap();
}
