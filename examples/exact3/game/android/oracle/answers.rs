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

mod audio;
mod contacts;
mod dispatch;
mod edges;
mod files;
mod host;
mod hosted;
mod input;
mod limits;
mod pump;
mod readings;
mod ring;
mod save;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod vulkan;
fn main() {
    edges::floats();
    edges::names();
    files::answers();
    ring::answers();
    contacts::answers();
    dispatch::answers();
    readings::answers();
    hosted::answers();
    input::answers();
    host::answers();
    pump::answers();
    save::answers();
    #[cfg(any(target_os = "linux", target_os = "android"))]
    vulkan::answers();
    pressure();
    keys();
    facts();
    audio::answers();
    limits::record();
}

mod k {
    include!(env!("GA_API"));
}

fn keys() {
    let mut dst = std::fs::File::create("keys.bin").unwrap();
    let mut seed = 123;
    for code in (-3..=128)
        .chain([i32::MIN, i32::MAX, 285])
        .chain((0..32).map(|_| random(&mut seed) as i32))
    {
        let name = android_keycode_to_physical(code);
        let id = KEY_TABLE
            .iter()
            .position(|k| k.0 == code)
            .map_or(0, |i| i + 1);
        dst.write_all(&code.to_le_bytes()).unwrap();
        dst.write_all(&[id as u8]).unwrap();
        write!(dst, "{:<12}", name.unwrap_or("")).unwrap();
    }
}

#[path = "adapter/facts.rs"]
mod facts_shim;
fn facts() {
    let mut dst = std::fs::File::create("facts.bin").unwrap();
    let mut checked = 0;
    let mut row = |w: u32, h: u32, d: f32, s: [u32; 4], record: bool| {
        let mut words = vec![w, h, d.to_bits()];
        words.extend(s);
        let got = k::ga_facts(w, h, d, s[0], s[1], s[2], s[3]).unwrap();
        match facts_from_holder_pixels(w, h, d, s) {
            Ok(f) => {
                words.push(0);
                let values = [
                    f.points[0],
                    f.points[1],
                    f.scale,
                    f.safe[0],
                    f.safe[1],
                    f.safe[2],
                    f.safe[3],
                ]
                .map(f32::to_bits);
                words.extend(values);
                assert_eq!(
                    values,
                    [got.x, got.y, got.scale, got.top, got.right, got.bottom, got.left]
                        .map(f32::to_bits),
                    "{w} {h} {d}"
                );
            }
            Err(e) => {
                let refusal = facts_shim::facts_from_holder_pixels(w, h, d, s).unwrap_err();
                assert_eq!(refusal.0, e.0, "{w} {h} {d}");
                words.push(match e.0.as_str(){
                    "Android display density must be finite and positive"=>1,
                    "Android holder dimensions must lie within 1..=8192 pixels"=>2,
                    "supply finite positive view extents and scale, 1 to 8192 pixels per side and nonnegative insets"=>3,
                    m if m.starts_with("holder pixels [") && m.contains(" rounded to [")=>4,
                    _=>panic!("{e:?}")
                });
                words.resize(15, 0);
            }
        }
        assert_eq!(words[7], got.status, "{w} {h} {d}");
        checked += 1;
        if record {
            for word in words {
                dst.write_all(&word.to_le_bytes()).unwrap();
            }
        }
    };
    for d in [
        1.,
        1.5,
        2.,
        2.625,
        2.75,
        3.,
        3.5,
        4.,
        213. / 160.,
        280. / 160.,
        300. / 160.,
        340. / 160.,
        120. / 160.,
        360. / 160.,
        450. / 160.,
    ] {
        for w in 1..=8192 {
            row(
                w,
                8193 - w,
                d,
                [48, 0, 24, 0],
                matches!(w, 1 | 2 | 377 | 8191 | 8192),
            );
        }
    }
    for n in [0, 1, 8192, 8193, u32::MAX] {
        row(n, 24, 1., [0; 4], true);
        row(24, n, 1., [0; 4], true);
    }
    for d in [
        0.,
        -0.,
        -1.,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MAX,
        f32::from_bits(1),
        f32::MIN_POSITIVE,
    ] {
        row(1, 1, d, [0; 4], true);
        row(8192, 99, d, [u32::MAX, 4, 0, 72], true);
    }
    let mut seed = 891;
    for _ in 0..96 {
        row(
            random(&mut seed) % 8192 + 1,
            random(&mut seed) % 8192 + 1,
            f32::from_bits(random(&mut seed)),
            std::array::from_fn(|_| random(&mut seed)),
            true,
        );
    }
    // Just below, at and above the four-pixel recovery limit.
    for side in [3, 4, 5, 8192] {
        row(side, 1, f32::MIN_POSITIVE, [0; 4], true);
        row(1, side, f32::MIN_POSITIVE, [0; 4], true);
    }
    // Feed the half-pixel addition run-time operands, including both
    // adjacent f32 densities at fractional and extreme scales.
    for scale in [0.125f32, 1., 1.5, 2.625, 3.5, f32::MIN_POSITIVE, f32::MAX] {
        for d in [scale.next_down(), scale, scale.next_up()] {
            for w in 1..=8192 {
                row(w, 8193 - w, std::hint::black_box(d), [0; 4], false);
            }
        }
    }
    println!("facts {checked}");
}
