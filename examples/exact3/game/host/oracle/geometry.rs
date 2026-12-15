use super::*;
use exact_gpu_device::Capabilities;
fn bits(f: f32) -> u32 {
    if f.is_nan() {
        f32::NAN.to_bits()
    } else {
        f.to_bits()
    }
}
pub fn compare() {
    use RenderScale::*;
    let mut seed = 456;
    let levels = [Level::Nominal, Level::Fair, Level::Serious, Level::Critical];
    for i in 0..10000 {
        let tier = i % 5;
        let scale = [Min, Low, Medium, High, Full][tier];
        let mut d = [0f32; 26];
        for v in &mut d {
            *v = (next(&mut seed) as i32 as f32) / 1e9
        }
        d[0] = d[0].abs() * 1000.;
        d[1] = d[1].abs() * 1000.;
        for v in &mut d[2..7] {
            *v = v.abs();
        }
        if i % 2 == 0 {
            d[i % 26] = f32::from_bits(next(&mut seed) as u32);
        }
        if i % 7 == 0 {
            d[0] = 1.5;
            d[2] = 1.;
        }
        let v = ViewFacts {
            points: [d[0], d[1]],
            scale: d[2],
            safe: d[3..7].try_into().unwrap(),
        };
        let mut result = [0u32; 14];
        assert_eq!(ffi::gh_geometry(tier as u32, &d, &mut result).unwrap(), 1);
        let mut expected = [0u32; 14];
        if let Ok((v, size)) = scale.scale_view_facts(v) {
            expected[..2].copy_from_slice(&size);
            expected[2..4].copy_from_slice(&v.points.map(bits));
            expected[4] = bits(v.scale);
            expected[5..9].copy_from_slice(&v.safe.map(bits));
        }
        let a = project_world_anchor(
            tier as u32,
            d[7..10].try_into().unwrap(),
            d[10..].try_into().unwrap(),
            v.points,
        );
        expected[9..].copy_from_slice(&[
            a.id,
            bits(a.screen_x),
            bits(a.screen_y),
            bits(a.depth),
            a.visible as u32,
        ]);
        assert_eq!(result, expected, "{i} {d:?}");
        let factor = if i < 4 {
            [0.575, 0.70, 0.80, 0.925][i]
        } else {
            d[7]
        };
        assert_eq!(
            ffi::gh_from_factor(factor).unwrap(),
            RenderScale::from_factor(factor).map_or(5, |s| s as u32)
        );
        assert_eq!(ffi::gh_factor(tier as u32).unwrap(), scale.factor());
        let (m, t) = (levels[i % 4], levels[(i / 4) % 4]);
        let hz = i as u32 % 121 + 1;
        assert_eq!(
            ffi::gh_pressure_max_hz(m as _, t as _, hz).unwrap(),
            pressure_max_hz(m, t, hz.try_into().unwrap()).get()
        );
        assert_eq!(
            ffi::gh_from_thermal(t as _).unwrap(),
            RenderScale::from_thermal(t) as u32
        );
        let req = next(&mut seed) as u32;
        let opt = if i % 3 == 0 {
            req
        } else {
            next(&mut seed) as u32
        };
        let failures = (i / 3 % 3) as u32;
        let mut calls = [0; 2];
        let mut count = 0;
        let r = negotiate_capabilities(Capabilities(req), Capabilities(opt), |mask| {
            calls[count] = mask.0;
            count += 1;
            if count <= failures as usize {
                Err(count as u32)
            } else {
                Ok(mask)
            }
        });
        let mut actual = [0; 2];
        assert_eq!(
            ffi::gh_caps(req, opt, failures, &mut actual).unwrap(),
            r.err().unwrap_or(0)
        );
        assert_eq!(actual, calls);
    }
    println!("10000 geometry, tier, pressure and capability cases");
}
