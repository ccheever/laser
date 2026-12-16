use std::{env, fs, path::PathBuf};
mod laser {
    include!(env!("CE_SIDES_RS"));
}

fn main() {
    let mut msg = [0; 128];
    let mut job = laser::ce_source_new().unwrap();
    let mut buffers = laser::ce_buffers_new().unwrap();
    let mut directory: Option<PathBuf> = None;
    let mut output = Vec::new();
    let mut db = Vec::new();
    let mut io = String::new();
    loop {
        let reply = laser::ce_build_request(job.cursor, &mut msg).unwrap();
        let op = laser::ce_source_offer(&mut job, reply).unwrap();
        let value = std::str::from_utf8(&msg[..job.count as usize]).unwrap();
        let ok = match op {
            1 => {
                println!("{value}");
                true
            }
            2 => env::var_os(value).is_some(),
            3 => match fs::read(value) {
                Ok(input) => {
                    let mut refs = Vec::new();
                    loop {
                        let step = laser::ce_build_render(
                            &input, &mut db, &mut refs, &mut output,
                        ).unwrap();
                        match laser::ce_buffers_accept(&mut buffers, step).unwrap() {
                            5 => {
                                output.truncate(buffers.used as usize);
                                break true;
                            }
                            1 => db.resize(buffers.image as usize, 0),
                            2 => refs.resize(buffers.offsets as usize, 0),
                            3 => output.resize(buffers.output as usize, 0),
                            4 => break false,
                            action => panic!("invalid build action {action}"),
                        }
                    }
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
                // Reuse the image loan for either kind of diagnostic.
                let room = laser::ce_build_message_room(io.as_bytes(), &output).unwrap();
                db.resize(room as usize, 0);
                let n = laser::ce_build_failure(job.cursor, io.as_bytes(), &output, &mut db).unwrap();
                panic!("{}", std::str::from_utf8(&db[..n as usize]).unwrap());
            }
            _ => panic!("engine build request failed at cursor {}", job.cursor),
        };
        assert!(laser::ce_source_complete(&mut job, op, ok).unwrap());
    }
}
