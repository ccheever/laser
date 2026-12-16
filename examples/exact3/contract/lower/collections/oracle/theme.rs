use cl_ffi as k;
use exact_kernel_style::style::{calc, metrics::Column, scale, theme};
use exact_kernel_style::{style::StyleValue, StyleId};
use theme::Kind::{Color, Length};

mod reference {
    use super::*;
    // ORIGINAL
    pub(super) fn run(
        text: &str,
        table: &theme::Table,
        host: Column,
        depth: u8,
    ) -> Option<Box<str>> {
        measure_length_in(text, table, host, depth)
    }
}
// BRIDGE

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn main() {
    const SEED: u64 = 0xc077ec7_116c;
    let mut random = SEED;
    let bases: Vec<_> = scale::names().collect();
    let mut theme_cases = 0;
    let mut alias_cases = 0;
    let mut dimensions = 0;
    for i in 0..1_000_000 {
        let r = next(&mut random) as usize;
        let base = bases[r % bases.len()];
        let other = bases[(r >> 8) % bases.len()];
        let literal = format!(" {}.{}px ", r % 1024, i % 101);
        let expr = format!("calc({other} + {literal})");
        let alias = [
            base, other, &expr, &literal, "", "x", "calc(bad", "☃", "1\n2", "#eee", "x\0y",
        ][i % 11];
        let table = theme::kinded([
            (
                base,
                other,
                false,
                if r & 16 == 0 { Color } else { Length },
                false,
            ),
            ("token", alias, false, Length, false),
            ("token", "0px", false, Length, true),
            (other, base, false, Length, true),
        ]);
        let _bound = theme::bind(&table);
        let column = (r % scale::COLUMNS.len()) as u32;
        let (name, host) = scale::COLUMNS[column as usize];
        let terminal = host == Column::Terminal;
        let mut buf = [0; 8];
        assert_eq!(collection_column(column, terminal, &mut buf), Some(name));
        assert_eq!(collection_column(column, !terminal, &mut buf), None);
        assert_eq!(
            collection_cell(base, column),
            scale::of(base, host).map(|v| scale::css(v).into())
        );
        let folded = collection_fold(&expr, column, false);
        assert_eq!(
            folded,
            scale::evaluate(&expr, host),
            "column {column} {expr}"
        );
        let style = StyleValue::Text(literal.as_str().into());
        let mut expected = exact_kernel_style::StyleProps::default();
        expected.set_dynamic(StyleId::MarginTop, &style).unwrap();
        let exact_kernel_style::style::Dimension::Points(v) = expected.margin_top else {
            panic!("{literal}")
        };
        assert_eq!(
            collection_style(&style).map(f32::to_bits),
            Some(v.to_bits()),
            "{literal}"
        );
        let depth = ((r >> 13) % 10) as u8;
        let input = match i % 10 {
            0 => format!("MIN(token, {literal})"),
            1 => format!("calc(token + max({base}, {literal}))"),
            2 => format!(" {base} "),
            3 => format!(" #token{}", r % 9),
            4 => format!("token\0{r}"),
            5 => format!("\t{other}\r\n"),
            6 => format!("calc(token{}px", r % 42),
            7 => format!("clamp({literal}, token, {other})"),
            8 => bases[(r >> 15) % bases.len()].into(),
            _ => char::from((i / 10) as u8).to_string(),
        };
        for text in [input.as_str(), "token"] {
            let want = reference::run(text, &table, host, depth);
            let got = measure_length_in(text, &table, column, depth);
            assert_eq!(
                got, want,
                "theme {SEED:x} {i} {text:?} {base} {other} {alias:?} {depth}"
            );
        }
        theme_cases += 1;
        alias_cases += 1;
        let bits = next(&mut random);
        let want = calc::narrow(f64::from_bits(bits)).to_bits();
        let got = if i % 2 == 0 {
            k::cl_col_normalize(false, 2, 1, 0, bits)
        } else {
            k::cl_col_normalize(false, 1, 2, bits, 0)
        };
        assert_eq!(
            got,
            Ok(1 << 32 | u64::from(want)),
            "dimension {SEED:x} {i} {bits:x}"
        );
        dimensions += 1;
    }
    // Exercise both input positions with each special bit pattern.
    for value in [
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::from_bits(0x8000000000000001),
    ] {
        let want = Ok(1 << 32 | u64::from(calc::narrow(value).to_bits()));
        assert_eq!(k::cl_col_normalize(false, 2, 1, 0, value.to_bits()), want);
        assert_eq!(k::cl_col_normalize(false, 1, 2, value.to_bits(), 0), want);
        dimensions += 2;
    }
    println!("seed={SEED:x} theme={theme_cases} alias={alias_cases} normalize={dimensions} scale={theme_cases} style={theme_cases}");
}
