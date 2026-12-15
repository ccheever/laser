use super::*;

fn check(name: &str, text: &str) {
    let span = Span::point(32, 1);
    let (code, data) = match text_box(name, text, span) {
        Ok([trim, edge]) => (0, format!("{trim}\0{edge}")),
        Err(e) => {
            assert_eq!(span, e.span);
            (1u64 << 32, format!("{}\0{}", e.id, e.message))
        }
    };
    emit(
        "text_box",
        name,
        text.as_bytes(),
        code | data.len() as u64,
        data.as_bytes(),
    );
}

pub fn run() {
    for name in ["text-box", "text-box-edge", "other"] {
        for text in [
            "",
            "\t\r\n\x0c",
            " normal ",
            "NORMAL",
            "trim-End",
            "TRIM-START",
            "none",
            "auto",
            "cap",
            "ex",
            "text",
            "text\u{a0}text",
            "ÎDEOGRAPHIC",
            "ideographi",
            "ideographic",
            "ideographic-ink",
            "TEXT ideographic-ink",
            "none none IDEOGRAPHIC",
            "none none",
            "Cap trim-both text",
            "trim-start cap alphabetic",
            "cap text trim-end",
            "ex\talphabetic none",
            "text  text",
            "calc(A B) unknown",
            "  TRIM-end  α  B\t c d ",
            "auto text",
            "ex  cap trim-both",
            " in  valid   trim-end",
            "none ideographic-ink trim-end",
            "none \x0B",
            "text  text text",
            "none ex",
            "trim-start trim-end",
        ] {
            check(name, text);
        }
        for left in [
            "cap",
            "EX",
            "text",
            "alphabetic",
            "normal",
            "none",
            "trim-start",
            "auto",
            "bad",
        ] {
            for right in [
                "cap",
                "text",
                "ALPHABETIC",
                "auto",
                "trim-end",
                "none",
                "bad",
            ] {
                check(name, &format!("{left}\t {right}"));
                check(name, &format!("trim-both {left}\r{right}"));
                check(name, &format!("{left} {right} trim-start"));
            }
        }
    }
}
