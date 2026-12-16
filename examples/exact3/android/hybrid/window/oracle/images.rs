// One process per side. The capture writes the actual Plan images and
// expected bytes, so the replacement never supplies its own oracle.
use exact_android::window::AndroidApp;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

#[test]
fn ah_window_images() {
    let work = PathBuf::from(std::env::var_os("AH_ADAPTER").unwrap());
    let reference = std::env::var_os("AH_TRACE").is_some();
    let path = work.join("images.bin");
    let mut writer = reference.then(|| BufWriter::new(File::create(&path).unwrap()));
    let mut reader = (!reference).then(|| BufReader::new(File::open(&path).unwrap()));
    let mut plans = Vec::new();
    for (i, source) in [
        "component App\n  view\n    text \"window\"\n",
        "component App\n  view\n    text \"é中🚀\"\n",
        include_str!("window-history.contract"),
    ]
    .iter()
    .enumerate()
    {
        let input = work.join(format!("window-{i}.plan"));
        if reference {
            std::fs::write(&input, contract::compile(source).unwrap().encode()).unwrap();
        }
        plans.push(std::fs::read(input).unwrap());
    }
    let mut seed = 0x69f4_cca7u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut accepted = 0;
    let mut bytes = Vec::new();
    let mut expected = Vec::new();
    for i in 0..1_000_000 {
        let plan = &plans[next() % plans.len()];
        let n = plan.len();
        let tag = (i >> 4) as u8;
        bytes.clear();
        match i % 16 {
            0..=3 => {
                bytes.extend_from_slice(&plan[..next() % n]);
                if i % 16 == 1 {
                    bytes.push(tag);
                }
            }
            4..=7 => {
                bytes.extend_from_slice(plan);
                bytes[next() % 16] = tag;
                bytes[next() % 8] ^= 1 << (next() % 8);
            }
            8..=11 => {
                bytes.extend_from_slice(&plan[..next() % 64]);
                bytes.extend((0..next() % 128).map(|_| next() as u8));
            }
            12..=14 => {
                bytes.extend_from_slice(plan);
                bytes.extend_from_slice(&[0xff, 0, tag, next() as u8]);
            }
            _ => {
                bytes.extend_from_slice(plan);
                if i % 1024 != 15 {
                    bytes[next() % n] = tag;
                }
            }
        }
        let (status, answer) = match AndroidApp::from_bytes(&bytes) {
            Ok(app) => {
                accepted += 1;
                assert_eq!(app.auth_epoch(), 0);
                assert_eq!(app.app.window_count(), 0);
                (1u8, app.app.plan().encode())
            }
            Err(message) => (0u8, message.into_bytes()),
        };
        if let Some(w) = &mut writer {
            w.write_all(&[status]).unwrap();
            w.write_all(&(answer.len() as u64).to_le_bytes()).unwrap();
            w.write_all(&answer).unwrap();
        }
        if let Some(r) = &mut reader {
            let mut header = [0; 9];
            r.read_exact(&mut header).unwrap();
            expected.resize(
                u64::from_le_bytes(header[1..].try_into().unwrap()) as usize,
                0,
            );
            r.read_exact(&mut expected).unwrap();
            assert_eq!(
                (status, &answer),
                (header[0], &expected),
                "image {i} {bytes:02x?}"
            );
        }
    }
    assert!(accepted > 0 && accepted < 1_000_000);
    if let Some(mut w) = writer {
        w.flush().unwrap();
    }
    if let Some(mut r) = reader {
        assert_eq!(r.read(&mut [0]).unwrap(), 0);
        std::fs::write(
            work.join("images.txt"),
            format!("1000000 {accepted} {}", 1_000_000 - accepted),
        )
        .unwrap();
    }
}
