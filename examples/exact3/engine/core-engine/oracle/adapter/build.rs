use std::{env, fs, path::PathBuf};
mod laser {
    include!(env!("CE_SIDES_RS"));
}

fn main() {
    let mut msg = [0; 128];
    let mut present = 0;
    let mut directory = None;
    let mut output = Vec::new();
    let mut ok = true;
    for step in 0.. {
        let reply = laser::ce_build_step(step, present, ok, &mut msg).unwrap();
        let value = std::str::from_utf8(&msg[..(reply >> 32) as usize]).unwrap();
        match reply as u32 {
            1 => println!("{value}"),
            2 => {
                let v = env::var_os(value);
                if step == 6 {
                    ok = v.is_some();
                    directory = v.map(PathBuf::from);
                } else if v.is_some() {
                    present |= 1 << (step - 2);
                }
            }
            3 => {
                let Ok(input) = fs::read(value) else {
                    ok = false;
                    continue;
                };
                let room = laser::ce_build_capacity(input.len() as u64).unwrap() as usize;
                let mut db = vec![0; room];
                let mut refs = vec![0; input.len() + 1];
                output.resize(room, 0);
                let n = laser::ce_sides(&input, &mut db, &mut refs, &mut output).unwrap();
                ok = n >= 0;
                if ok {
                    output.truncate(n as usize);
                }
            }
            4 => ok = fs::write(directory.as_ref().unwrap().join(value), &output).is_ok(),
            5 => return,
            6 => (),
            _ => panic!("engine build request failed at step {step}"),
        }
    }
}
