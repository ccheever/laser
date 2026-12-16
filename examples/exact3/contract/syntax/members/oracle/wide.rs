// Compare actual public return bytes, including a split inside a UTF-8 scalar.
// Length prefixes disambiguate arbitrary bytes in the compared output.
use contract_syntax::{anatomy::*, idioms::*, params::*, tool::*, *};
use std::io::Write;

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut count = 0;
    let mut emit = |value: String| {
        out.write_all(&value.len().to_le_bytes()).unwrap();
        out.write_all(value.as_bytes()).unwrap();
        count += 1;
    };
    let span = Span::default();
    for n in [65535, 65536, 65537, 1048576] {
        let name = "q".repeat(n);
        let mut wide = name.clone();
        wide.push_str("𐀀λ\u{e001}\0\u{e000}000000000000\n\t\\\"\u{1f}");
        let mut other = wide.clone();
        other.push('x');
        emit(ParamValue::Str(name.clone()).text());
        emit(ParamValue::Str(wide.clone()).text());
        emit(Tool::derive(&wide, &other));
        emit(written(&wide));
        emit(declared(&wide, &[&other, "", &wide]));
        emit(declared("n", &[&wide]));
        emit(method_fix(&wide));
        emit(argument(&wide, usize::MAX));
        let args = [Expr::Ident(wide.clone(), span), Expr::None(span)];
        for key in ["length", "\u{e001}", &other] {
            emit(method_form(key, &args));
        }
        emit(format!(
            "{:?}",
            (
                is_method(&wide),
                refusal(&wide),
                CallFailure::named(&wide),
                FetchFailure::named(&wide)
            )
        ));
        let p = ComponentParam {
            name: String::new(),
            kind: String::new(),
            default: String::new(),
            default_span: span,
            span,
            attrs: [&other, &wide, &wide]
                .into_iter()
                .enumerate()
                .map(|(i, key)| ParamAttr {
                    name: key.clone(),
                    value: ParamValue::Number(i as f64),
                    span,
                })
                .collect(),
        };
        let seq = Sequence {
            name: String::new(),
            gate: None,
            key: None,
            tracks: Expr::None(span),
            ended: None,
            span,
            options: p
                .attrs
                .iter()
                .enumerate()
                .map(|(i, a)| (a.name.clone(), Expr::Number(i as f64, span), span))
                .collect(),
        };
        for key in [&wide, &other, &name] {
            emit(format!("{:?}", (p.attr(key), seq.option(key))));
        }
        emit(
            Step::FailFetch {
                prefix: wide,
                kind: Some(FetchFailure::Decode),
                times: Some(u32::MAX),
                span,
            }
            .failure_line()
            .unwrap(),
        );
        emit(
            Step::FailCall {
                source: "\x1f".repeat(n),
                kind: CallFailure::Unavailable,
                times: 3,
                span,
            }
            .failure_line()
            .unwrap(),
        );
    }
    out.flush().unwrap();
    eprintln!("{count} wide answers");
}
