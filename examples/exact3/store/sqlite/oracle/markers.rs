use exact_store_api::{OpenDecision, Refusal, StoreDirectory, StoreKind};
use exact_store_sqlite::SqliteDirectory;
use std::fs;

fn crc(b: &[u8], poly: u32) -> [u8; 4] {
    let mut x = !0u32;
    for &byte in b {
        x ^= byte as u32;
        for _ in 0..8 {
            x = (x >> 1) ^ if x & 1 != 0 { poly } else { 0 };
        }
    }
    (!x).to_le_bytes()
}
fn header(version: u16, kind: u8) -> Vec<u8> {
    let mut v = b"ExBS\r\n\x1a\0".to_vec();
    v.extend(version.to_le_bytes());
    v.extend([kind, 0]);
    v.extend(crc(&v, 0x82f63b78));
    v
}
fn case(path: &str, b: &[u8], unit: usize, staged: bool) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join(if staged { "p.stage" } else { "p" });
    let file = dir.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut bytes = vec![0; unit * 4096];
    bytes.extend(b);
    fs::write(file, bytes).unwrap();
    let got = match SqliteDirectory
        .open_next_when(&temp.path().join("p"), &mut |_| OpenDecision::Reject)
    {
        Ok(None) => 0,
        Err(Refusal::DifferentStoreKind {
            found: StoreKind::NumberedFiles,
        }) => 1,
        Err(Refusal::DifferentStoreKind {
            found: StoreKind::NativeFileDirectory,
        }) => 2,
        _ => panic!("unexpected admission for {path}"),
    };
    let hex: String = b.iter().map(|b| format!("{b:02x}")).collect();
    println!("marker {path} {unit} {} {hex} {got}", staged as u8);
}
pub fn vectors() {
    let id = "cafecafecafecafecafecafecafecafe";
    // Check both ends of each ASCII interval with a valid nested log.
    for ch in ['0', '9', ':', '`', 'a', 'f', 'g', 'A'] {
        let leaf = format!("{}{ch}", "a".repeat(31));
        case(&format!("{leaf}/l0"), &header(3, 2), 0, false);
        case(&format!("{leaf}.stage/l0"), &header(3, 2), 0, false);
    }
    for version in [0, 1, 2, 3, 4, 5, 257] {
        let v = header(version, 2);
        for (path, unit) in [("0", 0), ("1", 0), ("0", 6), ("0", 7), ("1", 1)] {
            case(path, &v, unit, false);
        }
        case(&format!("{id}/0"), &v, 0, true);
        case(&format!("{id}.stage/l0"), &v, 0, false);
    }
    for log in [
        "l",
        "l01",
        "l+1",
        "l4294967295",
        "l4294967296",
        "l1",
        "l00000000001",
    ] {
        case(&format!("{id}/{log}"), &header(3, 2), 0, false);
    }
    case(&format!("{id}/l1"), &header(3, 3), 0, false);
    case(&format!("{}/0", id.to_uppercase()), &header(2, 2), 0, false);
    case("0", &header(1, 0)[..15], 0, false);
    case("selector", b"x", 0, false);
    let mut sel = header(2, 4);
    sel.resize(60, 0);
    sel[48] = 2;
    sel.extend(crc(&sel, 0xedb88320));
    case("selector.stage", &sel, 0, true);
    for i in [0, 8, 10, 12, 16, 48, 52, 60] {
        let mut b = sel.clone();
        b[i] ^= 1;
        case("selector.stage", &b, 0, false);
        case("0", &b, 0, false);
    }
    sel.push(0);
    case("selector.stage", &sel, 0, false);
}
