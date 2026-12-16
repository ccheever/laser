use exact_game_android::*;
use std::io::Write;

fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn pressure() {
    // android_host.rs, facts_pixel_roundtrip_and_android_input_laws, then
    // transitions at and near every comparison and arbitrary signed inputs.
    let mut dst = std::fs::File::create("pressure.bin").unwrap();
    let mut seed = 8917;
    for api in [33, 34, 0, 35, u32::MAX] {
        let mut state = PressureTracker::new(api);
        let mut events = vec![(0, 0), (1, 10), (2, 2), (3, 0)];
        for v in (-1..=16)
            .chain([i32::MIN, i32::MAX])
            .chain((0..32).map(|_| random(&mut seed) as i32))
        {
            events.extend([(1, v), (2, v)]);
        }
        events.push((3, 0));
        for (op, value) in events {
            match op {
                1 => {
                    state.on_trim(value);
                }
                2 => {
                    state.on_thermal(value);
                }
                3 => {
                    state.on_start();
                }
                _ => {}
            }
            dst.write_all(&api.to_le_bytes()).unwrap();
            dst.write_all(&value.to_le_bytes()).unwrap();
            dst.write_all(&[
                op,
                state.memory as u8,
                state.thermal as u8,
                map_memory_trim(value, api) as u8,
                map_thermal_status(value) as u8,
            ])
            .unwrap();
        }
    }
}

fn main() {
    pressure();
}
