use exact_game_durable::{FaultStore, Refusal, Step, Store};
const CAP: usize = 4194304;
const WORK: usize = 8192;
const ROUNDS: usize = 100;
fn cases(bench: bool) -> Vec<u8> {
    let mut v = vec![];
    if !bench {
        for row in include_str!("reference/game/durable/tests/names.txt").lines() {
            let name = row.split_once('\t').unwrap().1.replace("\\n", "\n");
            frame(&mut v, 0, 0, 0, name.as_bytes(), b"");
        }
        for n in [63, 64, 65] {
            frame(&mut v, 0, 0, 0, b"", b"");
            let name = vec![b'z'; n];
            for op in [1, 2, 7, 3] {
                frame(&mut v, op, 0, 0, &name, b"value");
            }
        }
        for op in [1, 2] {
            frame(&mut v, 0, 0, 0, b"", b"");
            frame(&mut v, 1, 0, 0, b"save", b"the previous whole blob");
            frame(
                &mut v,
                op,
                0,
                0,
                b"save",
                b"a completely different replacement",
            );
            frame(&mut v, 7, 0, 0, b"save", b"");
        }
        frame(&mut v, 0, 0, 0, b"", b"");
        for (op, k, y) in [(1, "z", "z"), (1, "a", "a"), (3, "a", ""), (3, "../a", "")] {
            frame(&mut v, op, 0, 0, k.as_bytes(), y.as_bytes());
        }
        frame(&mut v, 9, 3, 1, b"", b"");
        for tag in 1..=4 {
            frame(&mut v, 9, tag, 8193, b"", b"");
        }
        for seed in 0..=if cfg!(debug_assertions) { 3 } else { 0 } {
            for step in 1..=7 {
                frame(&mut v, 0, 0, 0, b"", b"");
                frame(&mut v, 1, 0, 0, b"save", b"the previous whole blob");
                if seed != 0 {
                    frame(&mut v, 6, seed, 0, b"", b"");
                }
                frame(&mut v, 4, step, 0, b"", b"");
                frame(
                    &mut v,
                    if step == 7 {
                        3
                    } else if step == 6 {
                        2
                    } else {
                        1
                    },
                    0,
                    0,
                    b"save",
                    b"a completely different replacement",
                );
                frame(&mut v, 7, 0, 0, b"save", b"");
                frame(&mut v, 1, 0, 0, b"save", b"retry!");
            }
        }
    }
    frame(&mut v, 0, 0, 0, b"", b"");
    let mut seed = 743;
    for _ in 0..if bench { 256 } else { 1024 } {
        let op = match random(&mut seed) % 14 {
            0 => 7,
            1 => 5,
            2 => 4,
            3..=5 => 3,
            6..=8 => 2,
            _ => 1,
        };
        let x = [b"a".as_slice(), b"z", b"ab", b"../bad", b"x", b"A.2", b""]
            [random(&mut seed) as usize % 7];
        let data = vec![random(&mut seed) as u8; random(&mut seed) as usize % 80];
        frame(
            &mut v,
            op,
            1 + random(&mut seed) % 7,
            random(&mut seed) % 4,
            x,
            &data,
        );
    }
    v
}
fn replay(input: &[u8], out: &mut Vec<u8>) {
    use Step::*;
    let mut s = FaultStore::default();
    for (op, a, b, x, y) in frames(input) {
        let name = std::str::from_utf8(x).unwrap();
        let step = || {
            [
                ParentDirectoryFlush,
                TemporaryWrite,
                FileFlush,
                Rename,
                DirectoryFlush,
                TransactionComplete,
                Drop,
            ][a as usize - 1]
        };
        let mut r = Ok(());
        match op {
            0 => s = FaultStore::default(),
            1 => r = s.put(name, y),
            2 => r = s.put_page(name, y),
            3 => r = s.drop(name),
            4 => s = s.stopping(step()),
            5 => s = s.stopping_on_call(step(), b as usize),
            #[cfg(debug_assertions)]
            6 => {
                use exact_game_durable::Seeded::*;
                s = s.seeded([WriteInPlace, DoneAtWrite, CommitButError][a as usize - 1]);
            }
            7 => s = s.reopen(),
            9 => {
                let e = &[
                    Refusal::Name,
                    Refusal::Unavailable,
                    Refusal::Quota { size: b as usize },
                    Refusal::Fault,
                ][a as usize - 1];
                out.extend(e.to_string().bytes());
                let (code, msg) = exact_game_durable::refusal::TABLE[a as usize - 1];
                out.extend(format!("{code}: {msg}").bytes());
                continue;
            }
            _ => unreachable!(),
        }
        word(
            out,
            match r {
                Ok(()) => 0,
                Err(Refusal::Name) => 1,
                Err(Refusal::Fault) => 4,
                _ => unreachable!(),
            },
        );
        let read = s.get(name);
        word(out, read.is_err() as u32);
        if let Ok(Some(bytes)) = read {
            word(out, bytes.len() as u32);
            out.extend(bytes);
        } else {
            word(out, u32::MAX);
        }
        let names = s.names().unwrap();
        word(out, names.iter().map(|s| 1 + s.len() as u32).sum());
        for k in &names {
            out.push(k.len() as u8);
            out.extend(k.bytes());
        }
        for k in names {
            let value = s.get(&k).unwrap().unwrap();
            out.extend((k.len() as u16).to_le_bytes());
            word(out, value.len() as u32);
            out.extend(k.bytes());
            out.extend(value);
        }
    }
}
