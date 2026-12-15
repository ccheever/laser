use super::*;

fn check(name: &str, text: &str) {
    let span = Span::point(2, 8);
    let mut bytes = vec![];
    let status = match timeline(name, text, span) {
        Ok(fields) => {
            bytes.extend((fields[0].len() as u32).to_le_bytes());
            bytes.extend(fields[0].as_bytes());
            bytes.push(fields[1].len() as u8);
            bytes.extend(fields[1].as_bytes());
            if let Some(inset) = fields.get(2) {
                bytes.extend(inset.as_bytes());
            }
            assert_eq!(fields.len(), if name == "view-timeline" { 3 } else { 2 });
            0
        }
        Err(err) => {
            assert_eq!(err.span, span);
            bytes = format!("{}\0{}", err.id, err.message).into_bytes();
            1u64 << 32
        }
    };
    emit(
        "timeline",
        name,
        text.as_bytes(),
        status | bytes.len() as u64,
        &bytes,
    );
}

pub fn run() {
    for name in ["view-timeline", "scroll-timeline", "other-timeline"] {
        for text in [
            "",
            "\x0c\t",
            ",",
            "--a, --b",
            "--a X, Y",
            "--a calc(1,2) X",
            "block",
            "--A",
            "--A\0Z \tY",
            "--α inline 0px",
            "--name 1 2 3 4",
            "--name 1 y 2",
            "--name\tX Y",
            "--name a b c X X",
            "--name (a b) y",
            "--name 1 X 2 X",
            "--name x 1px 5% y",
            "--name x a\u{a0}b",
            "--name ) x",
        ] {
            check(name, text);
        }
        for axis in [
            "block", "Inline", "x", "Y", "BLOCK", "iNLiNE", "X", "y", "inlineX", "a", "auto",
        ] {
            for rest in ["", " 10PX", " calc(1px + 2%) 0", " auto auto 1", " x"] {
                check(name, &format!("--Card {axis}{rest}"));
                check(name, &format!("--Card{rest}\t{axis}"));
            }
        }
    }
}
