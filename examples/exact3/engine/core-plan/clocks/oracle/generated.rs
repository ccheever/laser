// Run inside the untouched formatter's module in the oracle build only.
#[test]
fn cp_clock_generated_text() {
    use crate::clock_abi as k;
    let mut seed = 41u64;
    let mut input = Vec::new();
    let mut text = [0u8; 256];
    let mut invalid = 0usize;
    let mut completed = 0;
    for i in 0..1_500_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let dt = (seed % 300000000000000) as f64 - 60000000000000.25;
        let now = ((seed >> 17) % 9000000000) as f64 - 4400000000.5;
        let off = ((seed >> 34) % 1681) as f64 - 840.;
        let name = FORMATS[(seed as usize >> 16) % FORMATS.len()];
        input.clear();
        match i % 16 {
            0 => input.extend_from_slice(b"relative-reservation"),
            1 => input.extend_from_slice(b"time"),
            2 => input.extend_from_slice(&name.as_bytes()[..name.len() - 1]),
            3 => {
                input.extend_from_slice(name.as_bytes());
                input.push((i >> 4) as u8);
            }
            4 => input.extend_from_slice(b"\0a/\n\xc3\xa9"),
            5 => input.extend_from_slice(&seed.to_le_bytes()),
            6 => (),
            7 => input.resize(128, (i >> 4) as u8),
            _ => input.extend_from_slice(name.as_bytes()),
        }
        let bytes = &input[..];
        let decoded = std::str::from_utf8(bytes);
        let mut rows = [0; 14];
        let mut data = [0; 320];
        let mut meta = [0; 4];
        let mut ctx = [0; 132];
        let status = k::cp_time_context(
            false,
            dt.to_bits(),
            off.to_bits(),
            bytes,
            b"UTC",
            &mut meta,
            &mut ctx,
        )
        .unwrap();
        let write = k::cp_live_times_write(&mut rows, &mut data, 1, 2, true, 0, bytes).unwrap();
        let tag = k::cp_live_times_write(&mut rows, &mut data, 1, 0, true, 0, bytes).unwrap();
        let Ok(value) = decoded else {
            invalid += 1;
            assert_eq!(
                (status, write, tag),
                (2, 2, 2),
                "invalid input {i} {bytes:?}"
            );
            assert_eq!(
                k::cp_clocks_format_into(&mut text, dt, now, off, bytes, false),
                Ok(0),
                "invalid format {i} {bytes:?}"
            );
            continue;
        };
        let request = TimeRequest {
            datetime: dt,
            now,
            format: value,
            locale: "en",
            time_zone: "UTC",
            utc_offset: off,
        };
        let shown = english(&request).unwrap_or_default();
        let width = reservation(&request);
        for (reserve, want) in [(false, &shown), (true, &width)] {
            let got = k::cp_clocks_format_into(&mut text, dt, now, off, bytes, reserve).unwrap();
            assert!(got==want.len() as u64 && text[..got as usize]==*want.as_bytes(),
                "format {i} {dt:?} {now:?} {off:?} {bytes:?} {reserve} expected {want:?} got {got} {text:?}");
        }
        let reference = TimeContext {
            epoch_at_zero: dt,
            utc_offset: off,
            locale: value.into(),
            time_zone: "UTC".into(),
        };
        let actual = format!(
            "{}/{}/{}",
            f64::from_bits(meta[0]),
            f64::from_bits(meta[1]),
            std::str::from_utf8(&ctx[..meta[3] as usize]).unwrap()
        );
        assert_eq!(actual, reference.key(), "context {i} {bytes:?}");
        assert_eq!((status, write, tag), (0, 0, 0), "write {i} {bytes:?}");
        assert_eq!(rows[2], u64::from(value == "time"), "tag {i} {bytes:?}");
        let fmt = FORMATS.iter().position(|&s| s == value).map_or(
            if value == "relative-reservation" {
                10
            } else {
                11
            },
            |n| n + 1,
        );
        assert_eq!(rows[5], fmt as u64, "format id {i} {bytes:?}");
        completed += 1;
    }
    println!("GENERATED text {} {invalid}", completed + invalid);
}

#[test]
fn cp_clock_generated_math() {
    use crate::clock_abi as k;
    let mut seed = 41u64;
    let mut diffs = [0; 4];
    let mut distances = [0u64; 4];
    let mut count = 0;
    for _ in 0..1_500_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = f64::from_bits(seed);
        let y = 60000.0_f64;
        let r = libm::fmod(x, y);
        let by_libm = [
            libm::floor(x),
            libm::ceil(x),
            libm::round(x),
            if r < 0. { r + y } else { r },
        ];
        let platform = [x.floor(), x.ceil(), x.round(), x.rem_euclid(y)];
        let actual = [
            k::base_floor(seed),
            k::base_ceil(seed),
            k::base_round(seed),
            k::base_rem_euclid(seed, y.to_bits()),
        ];
        for i in 0..4 {
            let same = |a: f64, b: f64| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
            assert!(
                same(f64::from_bits(actual[i].unwrap()), by_libm[i]),
                "math {i} input {seed:x}"
            );
            if !same(platform[i], by_libm[i]) {
                diffs[i] += 1;
                distances[i] =
                    distances[i].max(platform[i].to_bits().abs_diff(by_libm[i].to_bits()));
            }
        }
        count += 1;
    }
    println!("GENERATED math {count} differences {diffs:?} maximum_bit_distance {distances:?}");
}

// Apply the same writes to a BTreeMap and to the public K staging ABI.
// Recycle slot numbers across generations and check publication ordering,
// payload, text and implicit ancestor removals at the end of each batch.
#[test]
fn cp_clock_generated_slots() {
    use crate::clock_abi as k;
    let mut seed = 41u64;
    let mut model = BTreeMap::new();
    let mut count = 0;
    let mut rows = vec![0; 1 + 13 * 1024];
    let mut data = vec![0; 320 * 1024];
    let mut effects = vec![0; 1 + 6 * 1024];
    let mut erasures = 0;
    for batch in 0..1024 {
        for _ in 0..1024 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let slot = (seed >> 32) & 255;
            let generation = (seed >> 48) & 3;
            let id = (generation << 32) | slot;
            let dt = (seed % 28) as f64 * 86400000.;
            if seed >> 63 == 0 {
                erasures += usize::from(model.remove(&(slot, generation)).is_some());
                assert_eq!(
                    k::cp_live_times_write(&mut rows, &mut data, id, 3, false, 0, b""),
                    Ok(0)
                );
            } else {
                model.insert((slot, generation), dt);
                assert_eq!(
                    k::cp_live_times_write(&mut rows, &mut data, id, 0, true, 0, b"time"),
                    Ok(0)
                );
                assert_eq!(
                    k::cp_live_times_write(&mut rows, &mut data, id, 1, true, dt.to_bits(), b""),
                    Ok(0)
                );
            }
            count += 1;
            assert_eq!(rows[0], model.len() as u64);
        }
        let mut cursor = [0; 3];
        let mut keep = false;
        while k::cp_clocks_prune(&mut rows, &mut data, &mut cursor, keep).unwrap() == 1 {
            let slot = cursor[2] & 0xffff_ffff;
            let generation = cursor[2] >> 32;
            keep = (slot + batch) % 17 != 0;
            if !keep {
                assert!(model.remove(&(slot, generation)).is_some());
            }
        }
        assert_eq!(cursor[0], 2);
        assert_eq!(
            k::cp_live_times_stage(&mut rows, &mut data, &mut effects, 0., 0., 0., false),
            Ok(0)
        );
        assert_eq!(rows[0], model.len() as u64);
        for (i, (&(slot, generation), &dt)) in model.iter().enumerate() {
            assert_eq!(rows[1 + 13 * i], (generation << 32) | slot);
            assert_eq!(rows[4 + 13 * i], dt.to_bits());
            let want = english(&TimeRequest {
                datetime: dt,
                now: 0.,
                format: "date-medium",
                locale: "en-US",
                time_zone: "UTC",
                utc_offset: 0.,
            })
            .unwrap();
            assert_eq!(
                &data[320 * i..320 * i + rows[9 + 13 * i] as usize],
                want.as_bytes()
            );
        }
    }
    println!("GENERATED slots {count} matched {erasures} explicit removals");
}
