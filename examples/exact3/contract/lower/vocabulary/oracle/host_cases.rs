// Reference functions copied verbatim by the harness from the private module.
use contract_lower::vocab;
use contract_syntax::{Expr, Span};
use exact_kernel_style::StyleId;
include!(env!("VOCAB_HOSTS"));
mod k {
    include!(env!("VOCAB_ABI"));
}
fn main() {
    let mut seed = 1159u64;
    let mut next = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as usize % n
    };
    let targets = [
        "ios", "tvos", "macos", "linux", "windows", "android", "watchos", "web", "", "Linux",
        "terminal",
    ];
    let columns = ["", "ios", "macos", "linux", "windows", "android"];
    let span = Span::default();
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for i in 0..n {
        let mut target = targets[next(targets.len())].to_string();
        if next(4) == 0 {
            target.push_str(&i.to_string());
        }
        let col = k::cl_style_hosts_column(target.as_bytes()).unwrap() as usize;
        assert_eq!(columns[col], column(&target).unwrap_or(""));
        let row = StyleId::ALL[next(StyleId::ALL.len())];
        let kind = next(10);
        let literal = match kind {
            0 => "none".into(),
            1 => "\tNoRmAl ".into(),
            2 => "\u{2009}NONE".into(),
            3 => vocab::default(row).unwrap_or("default").to_string(),
            4 => vocab::default(row).unwrap_or("").to_ascii_uppercase(),
            5 => format!("{i}px"),
            _ => String::new(),
        };
        let (value, tag) = match kind {
            7 => (Expr::None(span), 0),
            8 | 9 => (Expr::Bool(kind == 8, span), 6),
            _ => (Expr::Str(literal.clone(), span), 1),
        };
        let actual = k::cl_style_hosts_sets(
            row.bit() as u32,
            literal.as_bytes(),
            &[tag, 0, literal.len() as u32],
        )
        .unwrap();
        assert_eq!(actual, sets(row, &value), "{row:?} {value:?}");
    }
    println!("host_columns {n}\nhost_sets {n}");
}
