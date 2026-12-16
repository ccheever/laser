fn invalid_loans() -> usize {
    let mut count = 0;
    let mut stage = [0x1234_5678_9abc_def0; 33];
    for n in (0..=33).filter(|&n| n != 32) {
        let before = stage;
        assert_eq!(gm_passes::gm_passes_sizes(&mut stage[..n], 1, 0, 42),
                   Err(gm_passes::LaserError::ContractViolation));
        assert_eq!(stage, before);
        count += 1;
    }
    for (action, slot) in [(1, 31), (1, u32::MAX), (3, 0), (u32::MAX, 0)] {
        let before = stage;
        assert_eq!(gm_passes::gm_passes_sizes(&mut stage[..32], action, slot, 42),
                   Err(gm_passes::LaserError::ContractViolation));
        assert_eq!(stage, before);
        count += 1;
    }
    count
}

fn compare() -> usize {
    let mut expected = [[0; 31]; 3];
    let mut valid = [false; 3];
    let mut stages = [Sizes::default(); 3];
    let mut seed = 0x9659_ae1b_d451_ef17u64;
    let mut observed = 0;
    for frame in 0..4096 {
        for step in 0..16 {
            for i in 0..3 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let slot = ((seed >> 32) % 31) as u8;
                let bytes = match step % 4 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => expected[i][slot as usize],
                    _ => seed,
                };
                let pipeline = step == 0;
                let available = (frame + i) % 4 != 0;
                let kind = ((seed >> 56) % (if i == 1 { 3 } else { 2 })) as u32;
                let stock = if i == 0 { stock_compute } else { stock_render };
                let issued = stock(&mut expected[i], &mut valid[i], pipeline, slot, bytes, kind, available);
                let stage = &mut stages[i];
                if pipeline { stage.pipeline(); }
                if kind != 0 { stage.bind(slot, bytes); }
                assert_eq!(available && stage.upload(), issued);
                for j in 0..31 { assert_eq!(stage.length(j), expected[i][j as usize]); }
                assert_eq!(stage.0[31], u64::from(valid[i]));
                observed += 1;
            }
        }
    }
    observed
}

fn main() {
    println!("{} {}", compare(), invalid_loans());
}
