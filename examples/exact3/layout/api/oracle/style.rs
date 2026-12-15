use super::*;

fn parts(l: LengthValue) -> [u32; 2] {
    match l {
        LengthValue::Auto => [0, 0],
        LengthValue::Px(x) => [1, x.to_bits()],
        LengthValue::Percent(x) => [2, x.to_bits()],
        _ => unreachable!(),
    }
}
fn diagnostic(e: UnitDiagnostic) -> u32 {
    match e {
        UnitDiagnostic::NanInput => 1,
        UnitDiagnostic::Saturated => 2,
        UnitDiagnostic::ZeroDenominator => 3,
        UnitDiagnostic::FactorClamped => 4,
        UnitDiagnostic::NeedsIntrinsicSize => 7,
    }
}

// Use the observed build only to annotate the sequence of calls to the
// length service. Recompute all replies and style outputs with the stock lib.
pub fn generate(c: &mut Cases) {
    let path = std::env::var("LA_QUERIES").unwrap();
    #[cfg(observed)]
    let mut trace = BufWriter::new(std::fs::File::create(path).unwrap());
    #[cfg(not(observed))]
    let trace = std::fs::read_to_string(path).unwrap();
    #[cfg(not(observed))]
    let mut lines = trace.lines();
    let mut rng = Random(0x7472616365);
    for i in 0..1024 {
        let mut v = [0; 64];
        v[..7].copy_from_slice(&[
            12,
            i % 3,
            (i / 3) % 3,
            rng.next() >> 1,
            rng.next() >> 1,
            (i / 9) % 5,
            (i / 45) % 2,
        ]);
        for x in &mut v[7..11] {
            *x = rng.coordinate();
        }
        let lengths: [LengthValue; 16] = std::array::from_fn(|j| {
            let x = (rng.next() % 4000) as f32 / 64. - 30.;
            let l = match rng.next() % 20 {
                0 if i >= 270 => LengthValue::Px(f32::NAN),
                1 if i >= 270 => LengthValue::Percent(f32::INFINITY),
                2..=8 => LengthValue::Auto,
                9..=14 => LengthValue::Percent(x / 100.),
                _ => LengthValue::Px(x),
            };
            v[11 + 2 * j..13 + 2 * j].copy_from_slice(&parts(l));
            l
        });
        let s = BoxStyle {
            position: values::position(v[5]),
            box_sizing: if v[6] == 0 {
                BoxSizing::ContentBox
            } else {
                BoxSizing::BorderBox
            },
            border: values::sides(&v[7..]),
            padding: lengths[..4].try_into().unwrap(),
            inset: lengths[4..8].try_into().unwrap(),
            margin: lengths[8..12].try_into().unwrap(),
            size: lengths[12..14].try_into().unwrap(),
            max_size: lengths[14..16].try_into().unwrap(),
            ..Default::default()
        };
        let calc = CalcTable::default();
        let size = [unit(v[3]), unit(v[4])];
        let source = Source(Cell::new(0), Ok(LeafMetrics::fixed(size)));
        let block =
            HostBlock::measure(&source, [AXES[v[1] as usize], AXES[v[2] as usize]]).unwrap();
        for (k, (index, axis)) in [
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 0),
            (4, 1),
            (6, 1),
            (14, 0),
            (15, 1),
        ]
        .into_iter()
        .enumerate()
        {
            let pair = match resolve_length(lengths[index], Some(size[axis]), &calc) {
                Ok(None) => [0, 0],
                Ok(Some(x)) => [1, x.raw() as u32],
                Err(e) => [1 + diagnostic(e), 0],
            };
            v[43 + 2 * k..45 + 2 * k].copy_from_slice(&pair);
        }
        #[cfg(observed)]
        let _ = la_trace::take();
        let result = block.root_style(&s, &calc);
        let mut answer = vec![HostBlock::top_layer_style(&s).position as u32];
        let root = match result {
            Ok(ref style) => {
                answer.push(0);
                style
            }
            Err(e) => {
                answer.push(diagnostic(e));
                &s
            }
        };
        answer.push(root.position as u32);
        for l in root
            .inset
            .into_iter()
            .chain(root.margin)
            .chain(root.max_size)
        {
            answer.extend(parts(l));
        }
        #[cfg(observed)]
        {
            for (l, basis) in la_trace::take() {
                let [t, w] = parts(l);
                write!(trace, "{t} {w} {} ", basis.unwrap().raw() as u32).unwrap();
            }
            writeln!(trace).unwrap();
        }
        #[cfg(not(observed))]
        {
            answer.extend(
                lines
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .map(|s| s.parse::<u32>().unwrap()),
            );
            c.check(v, &answer);
        }
    }
    #[cfg(not(observed))]
    assert!(lines.next().is_none());
}
