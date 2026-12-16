use crate::{hex, list};

include!(concat!(env!("S"), "/report_original.rs"));

mod live {
    include!("../adapter/messages.rs");
    pub(super) fn render(code: u32, name: &str, detail: &str, fields: [u32; 3]) -> String {
        report_text(code, name, detail, fields)
    }
}

pub fn run(n: usize, emit: bool) {
    let mut state = 0x69fd827fu32;
    let mut done = 0;
    for i in 0..n {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let code = (i % 7) as u32;
        let group = i / 7;
        let mut name = match group % 5 {
            0 => String::new(),
            1 => "é\0点\n".into(),
            2 => "main".into(),
            3 => "variable `name`".into(),
            _ => format!("entry.{state}"),
        };
        let mut detail = format!("line {state}: ⌘\r\n");
        if group % 5 == 0 { detail.clear(); }
        if !emit && group % 1024 < 3 {
            name = "x".repeat(4095 + group % 1024) + "🌲";
            detail = "é".repeat(4096 + group % 1024);
        }
        if code == 4 || code == 5 { name.clear(); }
        if code >= 4 { detail.clear(); }
        let fields = match group % 5 {
            0 => [0, 1, 2],
            1 => [u32::MAX, 0, 10],
            2 => [9, 99, 0],
            3 => [1000000000, u32::MAX, 0],
            _ => [state, 0, state.rotate_right(3)],
        };
        let expected = report_text(code, &name, &detail, fields);
        if emit {
            println!("message {code} {} {} {} {}", hex(name.as_bytes()), hex(detail.as_bytes()),
                     list(&fields), hex(expected.as_bytes()));
        } else {
            assert_eq!(live::render(code, &name, &detail, fields), expected,
                       "{i} {code} {name:?} {detail:?} {fields:?}");
        }
        done += 1;
    }
    if !emit { println!("reflection_messages {done}"); }
}
