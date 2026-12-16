use exact_game_android::{AtomicSaveWriter, SaveSeq};
use exact_game_host::Refusal;
use std::io::Write;
pub fn answers() {
    let mut f = std::fs::File::create("files.bin").unwrap();
    let mut seed = 103;
    let root = "file-checks";
    std::fs::create_dir(root).unwrap();
    for i in 0..32 {
        let game = format!("g{i}");
        let a = SaveSeq {
            mount_id: super::random(&mut seed).into(),
            seq: super::random(&mut seed).into(),
        };
        let mut b = a;
        b.seq = b.seq.saturating_sub(1);
        let mut writer = AtomicSaveWriter::open(root, &game).unwrap();
        writer.write_envelope(a, b"cur", None).unwrap();
        let err = writer.write_envelope(b, b"old", None).unwrap_err();
        writer
            .write_envelope(b, b"aside", Some(&Refusal(String::new())))
            .unwrap();
        let leaf = format!("{game}.aside-{}-{}.save", b.mount_id, b.seq);
        assert_eq!(
            std::fs::read(std::path::Path::new(root).join(&leaf)).unwrap(),
            b"aside"
        );
        let mut data = [0u8; 256];
        data[..8].copy_from_slice(&a.mount_id.to_le_bytes());
        data[8..16].copy_from_slice(&a.seq.to_le_bytes());
        data[16..24].copy_from_slice(&b.seq.to_le_bytes());
        data[24..24 + game.len()].copy_from_slice(game.as_bytes());
        data[32..32 + leaf.len()].copy_from_slice(leaf.as_bytes());
        data[80..80 + err.0.len()].copy_from_slice(err.0.as_bytes());
        f.write_all(&data).unwrap();
    }
    std::fs::remove_dir_all(root).unwrap();
}
