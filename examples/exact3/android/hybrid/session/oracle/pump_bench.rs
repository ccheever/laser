mod k {
    include!("abi/hybrid.rs");
}

#[inline(never)]
fn controller(engine: &Engine, carrier: &mut Carrier) {
    let mut h = [0u64; 8];
    let mut status = k::ah_lib_pump_loader(&mut h, &[3, 42, 6, u64::MAX]).unwrap();
    while status == 4 {
        let [id, generation, ticket, op, _, _, now, _] = h;
        let mut reply = [id, generation, ticket, op, 0, 0, 0];
        match op {
            1 => engine.sync_auth_fence(),
            2 => Loader.pump(engine, &mut (), now),
            3 => {
                let (v, fence) =
                    exact_core_engine::ibex_carrier::drive_ibex_calls_with_fence(engine, carrier);
                reply[5] = v.len() as u64;
                reply[6] = fence as u64;
            }
            5 => {}
            _ => unreachable!(),
        }
        status = k::ah_lib_pump_loader(&mut h, &reply).unwrap();
    }
    assert_eq!(status, 0);
}

fn main() {
    use std::hint::black_box;
    let mut engine = Engine(RefCell::new(Vec::with_capacity(50)));
    let mut control = 0;
    let mut out = String::from("pair\tarm\tns\tchecksum\n");
    for i in 0..10 {
        for j in 0..3 {
            let arm = ["rust", "k", "repeat"][(i + j) % 3];
            let start = std::time::Instant::now();
            let mut checksum = 0u64;
            for t in 0..34000 {
                engine.0.get_mut().clear();
                let mask = black_box((1 << (t % 17)) - 1);
                let mut carrier = Some(Carrier(mask & 0x5555, mask & 0xaaaa));
                if arm == "k" {
                    controller(&engine, carrier.as_mut().unwrap());
                } else {
                    stock(&mut engine, &mut Loader, &mut (), &mut carrier, u64::MAX);
                }
                for &op in black_box(engine.0.get_mut()).iter() {
                    checksum = checksum.wrapping_mul(31).wrapping_add(op as u64);
                }
            }
            let ns = start.elapsed().as_nanos();
            if i == 0 && j == 0 {
                control = checksum;
            }
            assert_eq!(checksum, control);
            if i != 0 {
                out += &format!("{i}\t{arm}\t{ns}\t{checksum}\n");
            }
        }
    }
    print!("{out}");
}
