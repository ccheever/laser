// Included only in the scratch Rust reference, beside Tree. Keep the
// original visitor as the oracle, including its formatting and arm order.
#[test]
fn generated_layout() {
    const SEED: u64 = 0x92e39a71;
    let mut state = SEED;
    let mut out = [0u8; 8192];
    let mut diagnostics = Vec::new();
    let mut visits = 0;
    let mut refused = 0;
    let mut decimals = 0;
    let mut decimal_errors = 0;
    let max = u32::MAX as usize;
    assert_eq!(projected_len(max / 48, max % 48), Some(u32::MAX));
    assert_eq!(projected_len(max / 48, max % 48 + 1), None);
    assert_eq!(projected_len(max / 48 + 1, 0), None);
    assert_eq!(projected_len(usize::MAX, 0), None);
    for i in 0..1_000_000u32 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let at = Span::at(i + 1, 1, 9, 17);
        let value = match i % 8 {
            0 => f64::from_bits(state),
            1 => f64::from_bits(4f64.to_bits() - 3 + (state % 7)),
            2 => [f64::MAX, f64::INFINITY, f64::NAN, -0.0][(i as usize / 8) % 4],
            _ => (state % 100000) as f64 / 997.0,
        };
        let mut expr = Expr::Number(value, at);
        let text = match i % 65536 {
            0 => "é".repeat(32768),
            1 => String::new(),
            _ => format!("\n{}\r🦀{state:x}", char::from(i.to_le_bytes()[0])),
        };
        let noise = Expr::Str(text, at);
        for j in 0..((state >> 60) % 4) {
            let other = Box::new(if j == 0 {
                noise.clone()
            } else {
                Expr::Number(j as f64 + 3.0, at)
            });
            let condition = Box::new(Expr::Number(10., at));
            expr = if state & (1 << j) == 0 {
                Expr::Ternary(condition, Box::new(expr), other, at)
            } else {
                Expr::Match {
                    var: "v".into(),
                    subject: condition,
                    some: other,
                    none: Box::new(expr),
                    span: at,
                }
            };
        }
        let attrs = [
            Attr {
                name: "line-height".into(),
                span: at,
                written: true,
                value: noise,
            },
            Attr {
                name: if i % 17 == 0 {
                    "line-heights"
                } else {
                    "line-height"
                }
                .into(),
                span: at,
                written: i % 2 == 0,
                value: expr,
            },
        ];
        diagnostics.clear();
        super::line_height::multiplier(&attrs, &mut diagnostics);
        let mut t = Tree::new();
        t.attrs(&attrs);
        let mut data = t.finish();
        let n = wl_ffi::cl_warnings_layout(&data, 1, &mut out)
            .unwrap_or_else(|e| panic!("case {i} {e:?} {data:?}")) as usize;
        let mut pos = 0;
        for error in &diagnostics {
            let end = pos + 28 + error.message.len();
            let word_at = |j| u32::from_le_bytes(out[pos + j..pos + j + 4].try_into().unwrap());
            let occurrence = word_at(24) as usize;
            let s = error.span;
            assert!(
                end <= n
                    && word_at(0) as usize == end - pos
                    && IDS.get(word_at(4) as usize) == Some(&error.id)
                    && [word_at(8), word_at(12), word_at(16), word_at(20)]
                        == [s.line, s.col, s.end_col, s.source_id]
                    && data.get(48 * occurrence + 20..48 * occurrence + 36)
                        == Some(&out[pos + 8..pos + 24])
                    && &out[pos + 28..end] == error.message.as_bytes(),
                "case {i} {data:?} expected {error:?} at {pos} got {:?}",
                &out[..n.min(out.len())]
            );
            pos = end;
        }
        assert_eq!(n, pos, "case {i} {data:?}");
        visits += 1;

        // Start with a valid projection. Violate exactly one structural
        // invariant, alternately requesting zero space or a full reply.
        match (i / 2) % 5 {
            0 => data[0] = u8::try_from((i / 10) % 255 + 1).unwrap(),
            1 => data[52..56].copy_from_slice(&u32::MAX.to_le_bytes()),
            2 => data[56..60].copy_from_slice(&1u32.to_le_bytes()),
            3 => data[64..68].copy_from_slice(&u32::MAX.to_le_bytes()),
            _ => {
                let start = u32::from_le_bytes(data[60..64].try_into().unwrap()) as usize;
                data[start] = 128 + i.to_le_bytes()[1] % 128;
                assert!(std::str::from_utf8(&data[start..start + 11]).is_err());
            }
        }
        let cap = if i % 2 == 0 { 0 } else { out.len() };
        assert_eq!(
            wl_ffi::cl_warnings_layout(&data, 1, &mut out[..cap]).ok(),
            Some(u32::MAX - 1),
            "malformed case {i} {data:?}"
        );
        refused += 1;

        // Decimal fragments consumed by the width and scrolling visitors.
        let token = match i % 65536 {
            0 => "".into(),
            1 => "-NaN".into(),
            2 => "+inf".into(),
            3 => "0".repeat(65535) + "1",
            _ => match state >> 61 {
                0 => format!("{state}e+"),
                1 => format!("{}.{state}", char::from(i.to_le_bytes()[0])),
                2 => format!("-.{state}"),
                3 => format!("{state}e-{}", i % 360),
                _ => format!("+{}.{state}E{}", i % 79, i % 310),
            },
        };
        let k =
            wl_ffi::num_parse_f64(token.as_bytes()).unwrap_or_else(|e| panic!("{token:?} {e:?}"));
        match token.parse::<f64>() {
            Ok(x) => assert!(
                k.status == 0
                    && (k.bits == x.to_bits() || x.is_nan() && f64::from_bits(k.bits).is_nan()),
                "{token:?} Rust {x:?} K bits {} status {}",
                k.bits,
                k.status
            ),
            Err(_) => {
                assert_ne!(k.status, 0, "{token:?}");
                decimal_errors += 1;
            }
        }
        decimals += 1;
    }
    std::fs::write(
        std::env::var("WL_GENERATED").unwrap(),
        format!("{SEED} {visits} {refused} {decimals} {decimal_errors}"),
    )
    .unwrap();
}
