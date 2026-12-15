use super::*;
use exact_forma as forma;
use exact_kernel_style::style::theme::typeface;
include!("stack_input.rs");

struct Lowerer {
    theme: Vec<theme::ThemeEntry>,
    responses: Vec<Vec<u8>>,
    count: u32,
    mode: u32,
}

fn text(dst: &mut Vec<u8>, value: &str) {
    dst.extend((value.len() as u32).to_le_bytes());
    dst.extend(value.as_bytes());
}

impl Lowerer {
    // Fixture for the external font declaration operation. Record every call
    // and successful, unchanged or diagnostic response in declaration order.
    fn replace_family(&mut self, e: &mut Expr) -> Result<(), usize> {
        let Expr::Str(family, span) = e else { panic!() };
        let row = span.line as usize;
        let reply = match (self.count + self.mode) % 6 {
            0 => 2,
            1 => 1,
            2 => 65536,
            3 => 131071,
            _ => 65536 + self.count,
        };
        self.count += 1;
        let out = &mut self.responses[row];
        out.push(1);
        text(out, family);
        out.extend(reply.to_le_bytes());
        if reply == 2 {
            return Err(row);
        }
        if reply > 1 {
            *e = Expr::Number(f64::from(reply - 65536), *span);
        }
        Ok(())
    }
    fn push(&mut self, index: usize) {
        self.responses[index].push(2);
    }
}
include!("stack_body.rs");

pub fn run() {
    use forma::Kind::{Color, Family, Type};
    let samples = [
        (Family, " Aa ", vec!["Aa", "B", "Aa"]),
        (Family, "", vec!["  ", " x "]),
        (Type, "  1px  ", vec!["1em Aa"]),
        (Type, "bad", vec!["2px B"]),
        (
            Type,
            " italic 600 12px/1.1 \u{85}Aa  ",
            vec!["1px Aa", "1px aa"],
        ),
        (Type, "1px 天", vec!["1px 天", "2px 天", "1px B"]),
        (Type, " -exact-head 'A,B', A  ", vec![]),
        (Color, "  raw  ", vec!["1px Aa"]),
    ];
    for mode in 0..6 {
        for a in 0..samples.len() {
            for b in 0..samples.len() {
                let theme: Vec<_> = [a, b, a]
                    .into_iter()
                    .enumerate()
                    .map(|(i, k)| {
                        let (kind, base, alts) = &samples[k];
                        theme::ThemeEntry {
                            inherited: false,
                            name: String::new(),
                            role: None,
                            kind: *kind,
                            value: (*base).into(),
                            slices: alts.iter().map(|s| s.to_string()).collect(),
                            span: Span::point(i as u32, 1),
                        }
                    })
                    .collect();
                let (data, _) = stack_stream(&theme);
                let mut cx = Lowerer {
                    responses: vec![vec![]; theme.len()],
                    theme,
                    count: 0,
                    mode,
                };
                let rows = cx.theme_stacks();
                let mut expected = vec![];
                for (i, value) in rows.iter().enumerate() {
                    expected.extend(&cx.responses[i]);
                    expected.push(3);
                    text(&mut expected, value);
                }
                emit("stacks", "", &data, rows.len() as u64, &expected);
            }
        }
    }
}
