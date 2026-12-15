// Deterministic differential test. Run with the original release crate and
// the generated K bindings together, outside the adapter and its call trace.
use contract_syntax::{anatomy::*, idioms::*, params::*, tool::Tool, *};
use members_ffi as k;

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn name(seed: &mut u64) -> String {
    let extras = [
        "",
        "length",
        "now",
        "sort",
        "toSorted",
        "substring",
        "findIndex",
        "sortBy",
        "replace",
        "parseFloat",
        "timeout",
        "unknown-source",
        "part",
        "λ",
        "a\0b",
    ];
    let pool = [
        'İ', 'K', 'Σ', 'ß', 'ẞ', 'ſ', 'Ⱥ', 'Ω', '\u{307}', '\0', '\n', '\t', '\\', '"', '✨', 'p',
        'a', 't',
    ];
    let w = next(seed) as usize % (METHODS.len() + extras.len());
    let s = if w < METHODS.len() {
        METHODS[w]
    } else {
        extras[w - METHODS.len()]
    };
    let mut chars: Vec<_> = s.chars().collect();
    for _ in 0..next(seed) % 4 {
        let i = next(seed) as usize % (chars.len() + 1);
        let c = pool[next(seed) as usize % pool.len()];
        match next(seed) % 5 {
            0 if i < chars.len() => {
                chars.remove(i);
            }
            1 if i < chars.len() => chars[i] = c,
            2 if i + 1 < chars.len() => chars.swap(i, i + 1),
            3 => chars.iter_mut().for_each(char::make_ascii_uppercase),
            _ => chars.insert(i, c),
        }
    }
    chars.into_iter().collect()
}

fn main() {
    let mut seed = 0x9e3779b97f4a7c15;
    let span = Span::default();
    let fetch = [
        FetchFailure::Timeout,
        FetchFailure::Refused,
        FetchFailure::Status,
        FetchFailure::Decode,
    ];
    let call = [
        CallFailure::UnknownSource,
        CallFailure::BadArguments,
        CallFailure::Unavailable,
    ];
    let mut dst = [0u8; 1024];
    let mut done = 0;
    for case in 0..1_000_000 {
        let start = seed;
        let s = name(&mut seed);
        let b = s.as_bytes();
        let mut text = String::new();
        for _ in 0..next(&mut seed) % 17 {
            text.push(char::from(next(&mut seed) as u8));
        }
        text.push_str(&s);
        let ix = match case % 8 {
            0 => 0,
            1 => 1,
            2 => u64::from(u32::MAX),
            3 => 1 << 32,
            4 => u64::MAX,
            _ => next(&mut seed),
        };
        macro_rules! same {
            ($tag:expr,$actual:expr,$expected:expr) => {
                assert_eq!(
                    $actual, $expected,
                    "{} case={case} seed={start:#x} name={s:?} text={text:?} index={ix}",
                    $tag
                )
            };
        }
        macro_rules! output {
            ($op:ident, $expected:expr, $($arg:expr),+) => {{
                let rust:Option<String>=$expected;
                let len=k::$op($($arg,)+ &mut dst).unwrap_or_else(|e|panic!("{} case={case} seed={start:#x} {s:?} {text:?} {e:?}",stringify!($op)));
                let actual=(len!=u32::MAX).then(|| &dst[..len as usize]);
                same!(stringify!($op),actual,rust.as_deref().map(str::as_bytes));
            }}
        }
        same!("is_method", k::cs_is_method(b).unwrap(), is_method(&s));
        output!(cs_refusal, refusal(&s), b);
        output!(cs_method_fix, Some(method_fix(&s)), b);
        output!(
            cs_argument,
            Some(argument(&s, usize::try_from(ix).unwrap())),
            b,
            ix
        );
        let count = next(&mut seed) % 4;
        let ident = next(&mut seed) & 1 != 0 && count != 0;
        let mut args = vec![Expr::None(span); count as usize];
        if ident {
            args[0] = Expr::Ident(text.clone(), span);
        }
        output!(
            cs_method_form,
            Some(method_form(&s, &args)),
            b,
            u32::try_from(count).unwrap(),
            ident,
            text.as_bytes()
        );
        output!(
            cs_tool_derive,
            Some(Tool::derive(&s, &text)),
            b,
            text.as_bytes()
        );
        output!(cs_anatomy_written, Some(written(&s)), b);
        let mut groups = text.clone();
        groups.push_str(&s);
        let end = u32::try_from(text.len()).unwrap();
        let last = u32::try_from(groups.len()).unwrap();
        output!(
            cs_anatomy_declared,
            Some(declared(&s, &[&text, "", &s])),
            b,
            groups.as_bytes(),
            &[end, end, last]
        );

        let bits = match case % 10 {
            0 => 0x8000000000000000,
            1 => 1e15f64.to_bits() + next(&mut seed) % 9 - 4,
            2 => next(&mut seed) & 0x800fffffffffffff,
            3 => next(&mut seed) | 0x7ff0000000000000,
            4 => ((next(&mut seed) % 1_000_000_000_000_000) as f64).to_bits(),
            _ => next(&mut seed),
        };
        output!(
            cs_param_text,
            Some(ParamValue::Number(f64::from_bits(bits)).text()),
            true,
            bits,
            b""
        );
        output!(
            cs_param_text,
            Some(ParamValue::Str(text.clone()).text()),
            false,
            0,
            text.as_bytes()
        );
        let mut p = ComponentParam {
            name: String::new(),
            kind: String::new(),
            default: String::new(),
            default_span: span,
            attrs: vec![],
            span,
        };
        let mut seq = Sequence {
            name: String::new(),
            gate: None,
            key: None,
            tracks: Expr::None(span),
            options: vec![],
            ended: None,
            span,
        };
        let mut store = String::new();
        let mut pairs = vec![];
        let keys = [
            s.as_str(),
            text.as_str(),
            "",
            "range",
            "λ",
            "a\0",
            "ab",
            "ba",
        ];
        for id in 0..u32::try_from(next(&mut seed) % 7).unwrap() {
            let key = keys[next(&mut seed) as usize % keys.len()];
            let left = u32::try_from(store.len()).unwrap();
            store.push_str(key);
            pairs.extend([left, u32::try_from(store.len()).unwrap(), id]);
            p.attrs.push(ParamAttr {
                name: key.into(),
                value: ParamValue::Number(id.into()),
                span,
            });
            seq.options
                .push((key.into(), Expr::Number(id.into(), span), span));
        }
        let key = keys[next(&mut seed) as usize % keys.len()];
        let attr = p.attr(key).map(|x| {
            p.attrs
                .iter()
                .position(|a| std::ptr::eq(x, &a.value))
                .unwrap()
        });
        let opt = seq.option(key).map(|x| {
            seq.options
                .iter()
                .position(|a| std::ptr::eq(x, &a.1))
                .unwrap()
        });
        let position = |v: u32| (v != u32::MAX).then_some(v as usize);
        same!(
            "attr",
            position(k::cs_param_attr(key.as_bytes(), store.as_bytes(), &pairs).unwrap()),
            attr
        );
        same!(
            "option",
            position(k::cs_sequence_option(key.as_bytes(), store.as_bytes(), &pairs).unwrap()),
            opt
        );

        let kind = fetch[next(&mut seed) as usize % fetch.len()];
        let other = call[next(&mut seed) as usize % call.len()];
        let word = match case % 4 {
            0 => kind.word(),
            1 => other.word(),
            _ => s.as_str(),
        };
        same!(
            "fetch named",
            k::cs_failure_named(false, word.as_bytes()).unwrap(),
            FetchFailure::named(word).map_or(u32::MAX, |v| v as u32)
        );
        same!(
            "call named",
            k::cs_failure_named(true, word.as_bytes()).unwrap(),
            CallFailure::named(word).map_or(u32::MAX, |v| v as u32)
        );
        let times = match case % 5 {
            0 => 0,
            1 => u32::MAX,
            _ => u32::try_from(next(&mut seed) >> 32).unwrap(),
        };
        let kind = (next(&mut seed) & 1 == 0).then_some(kind);
        let n = (next(&mut seed) & 1 == 0).then_some(times);
        let step = Step::FailFetch {
            prefix: text.clone(),
            kind,
            times: n,
            span,
        };
        output!(
            cs_failure_line,
            step.failure_line(),
            10,
            text.as_bytes(),
            kind.map_or(u32::MAX, |x| x as u32),
            n.is_some(),
            times
        );
        let step = Step::FailCall {
            source: text.clone(),
            kind: other,
            times,
            span,
        };
        output!(
            cs_failure_line,
            step.failure_line(),
            11,
            text.as_bytes(),
            other as u32,
            true,
            times
        );

        let key = if case % 3 == 0 { "part" } else { key };
        let attr = Attr {
            name: key.into(),
            span,
            written: true,
            value: Expr::Str(s.clone(), span),
        };
        let mut view = [Node::Element {
            tag: "div".into(),
            positional: vec![],
            attrs: vec![attr],
            children: vec![],
            span,
            instance: 0,
        }];
        let marks = take_marks(&mut view);
        let mut keep = [99];
        let mut rows = [99; 4];
        let count = k::cs_take_marks(
            1,
            &[0, 1, 1, 0, 1],
            &[0, u32::try_from(key.len()).unwrap(), 17],
            key.as_bytes(),
            &mut [0],
            &mut keep,
            &mut rows,
        )
        .unwrap();
        same!("marks", count as usize, marks.len());
        if let Node::Element { attrs, .. } = &view[0] {
            same!("retention", keep[0] as usize, attrs.len());
        }
        if let Some(m) = marks.first() {
            same!("mark fields", rows, [17, 0, 0, u32::from(m.own)]);
        }
        done += 1;
    }
    // Rust accepts only valid str. Probe malformed bytes before that boundary.
    let mut invalid = 0;
    for byte in 0..=255 {
        let input = [byte];
        if std::str::from_utf8(&input).is_err() {
            assert_eq!(
                k::cs_method_fix(&input, &mut dst).unwrap(),
                u32::MAX,
                "byte {byte}"
            );
            assert_eq!(
                k::cs_failure_line(10, &input, u32::MAX, false, 0, &mut dst).unwrap(),
                u32::MAX,
                "byte {byte}"
            );
            invalid += 1;
        }
    }
    println!("{done} generated cases per text entry, {invalid} invalid bytes");
}
