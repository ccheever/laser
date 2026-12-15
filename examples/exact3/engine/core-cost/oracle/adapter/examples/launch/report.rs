use exact_core_cost::k::*;
pub fn launch<T>(open: fn() -> T) {
    let mut arg = String::new();
    let mut measured = None;
    let mut step = 0;
    let mut ok = true;
    loop {
        step = cc_launch_request(step, arg.as_bytes(), ok).unwrap();
        match step {
            0 => return,
            1 => arg = std::env::args().nth(1).unwrap_or_default(),
            2 => measured = Some(exact_engine_cost::measured(open)),
            3 => {
                let cost = &measured.as_ref().unwrap().1;
                let mut d = [0; 128];
                let n = cc_report(cost.instructions, cost.ns, &mut d).unwrap();
                ok = n != u32::MAX;
                if ok {
                    println!("{}", std::str::from_utf8(&d[..n as usize]).unwrap());
                }
            }
            4 => std::mem::forget(measured.take().unwrap().0),
            _ => panic!("launch refused"),
        }
    }
}
