use std::{env, fs, path::PathBuf};
mod laser {
    include!(env!("CE_SIDES_RS"));
}

fn main() {
    let mut msg = [0; 128];
    let mut cursor = 0;
    let mut directory: Option<PathBuf> = None;
    let mut output = Vec::new();
    let mut db = Vec::new();
    let mut io = String::new();
    loop {
        let reply = laser::ce_build_request(cursor, &mut msg).unwrap();
        let value = std::str::from_utf8(&msg[..(reply >> 32) as usize]).unwrap();
        let ok = match reply as u32 {
            1 => {
                println!("{value}");
                true
            }
            2 => env::var_os(value).is_some(),
            3 => match fs::read(value) {
                Ok(input) => {
                    let room = laser::ce_build_capacity(input.len() as u64).unwrap() as usize;
                    db.resize(room, 0);
                    let mut refs = vec![0; input.len() + 1];
                    output.resize(room, 0);
                    let n = laser::ce_sides(&input, &mut db, &mut refs, &mut output).unwrap();
                    if n >= 0 {
                        output.truncate(n as usize);
                    }
                    n >= 0
                }
                Err(error) => {
                    io = format!("{error:?}");
                    false
                }
            },
            4 => match fs::write(directory.as_ref().unwrap().join(value), &output) {
                Ok(()) => true,
                Err(error) => {
                    io = format!("{error:?}");
                    false
                }
            },
            5 => return,
            6 => true,
            7 => {
                directory = env::var_os(value).map(PathBuf::from);
                directory.is_some()
            }
            0 => {
                // The image loan has expired and already fits a render failure.
                if db.len() < io.len() + 64 {
                    db.resize(io.len() + 64, 0);
                }
                let n = laser::ce_build_failure(cursor, io.as_bytes(), &output, &mut db).unwrap();
                panic!("{}", std::str::from_utf8(&db[..n as usize]).unwrap());
            }
            _ => panic!("engine build request failed at cursor {cursor}"),
        };
        cursor = laser::ce_build_next(cursor, ok).unwrap();
    }
}
