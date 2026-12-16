// Exercise real host lengths. Zero-filled input pages stay lazy.
use exact_game_audio::*;
use exact_game_core::Tick;
fn observe(name: &str, n: usize, f: impl FnOnce() -> String + std::panic::UnwindSafe) {
    match std::panic::catch_unwind(f) {
        Ok(answer) => println!("{name} {n} {answer}"),
        Err(_) => println!("{name} {n} PANIC"),
    }
}
fn main() {
    let wide = 1usize << 32;
    let mut bytes = vec![0u8; wide];
    for n in [1744830450, 1744830451, wide - 1, wide] {
        observe("decode", n, || {
            format!("{:?}", decode(&bytes[..n]).unwrap_err())
        });
        observe("into", n, || {
            let mut batch = Batch {
                history: 77,
                commands: vec![AudioCommand::at(Tick(2), AudioKind::Silence)],
                ..Batch::default()
            };
            let e = decode_into(&bytes[..n], &mut batch).unwrap_err();
            format!("{e:?} {} {}", batch.history, batch.commands.len())
        });
        observe("bank", n, || {
            Audio::decode(&bytes[..n]).unwrap_err().to_string()
        });
        observe("plain", n, || {
            Audio::decode_plain(&bytes[..n]).unwrap_err().to_string()
        });
    }
    // Nonzero prefix. The count is legal against the whole input.
    bytes[0] = 1;
    bytes[12] = 1;
    bytes[16] = 1;
    bytes[28..32].copy_from_slice(&1000000000u32.to_le_bytes());
    bytes[44] = 0xff;
    observe("tag", wide, || format!("{:?}", decode(&bytes).unwrap_err()));
    drop(bytes);
    for n in [255, 256, 257, 38347921, 38347922] {
        let batch = Batch {
            rate: 48000,
            hz: 60,
            commands: vec![AudioCommand::at(Tick(0), AudioKind::Silence); n],
            ..Batch::default()
        };
        observe("encode", n, || {
            let bytes = encode(&batch);
            let hash = bytes.iter().fold(0xcbf29ce484222325u64, |h, &x| {
                (h ^ x as u64).wrapping_mul(1099511628211)
            });
            if n < 1000 {
                assert_eq!(decode(&bytes).unwrap().commands.len(), n);
                let mut broken = bytes.clone();
                *broken.last_mut().unwrap() = 255;
                let mut prior = batch.clone();
                let err = decode_into(&broken, &mut prior).unwrap_err();
                assert!(prior.commands.is_empty());
                println!("boundary {n} {err:?}");
            }
            format!("{} {hash}", bytes.len())
        });
    }
}
