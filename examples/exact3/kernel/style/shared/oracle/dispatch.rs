use exact_kernel_style::diagnostic;
const WIDE_CAP: usize = 4096;
macro_rules! report {
    ($source:literal,$fmt:literal) => {{
        assert!(include_str!($source).contains($fmt));
        diagnostic(format_args!($fmt))
    }};
}
fn main() {
    let cases = [
        "",
        "token",
        "path/abc.css",
        "é🎨",
        "wide\ncolor",
        "o:k",
        ":",
        "{ v }",
    ];
    let ids = [0u16, 1, 15, 16, 255, 4095, 0xcafe, 65535];
    if let Some(arg) = std::env::args().nth(1) {
        let i: usize = arg.parse().unwrap();
        let text = cases[i % 8];
        let id = ids[i % 8];
        let line = u32::from(id);
        let column = u32::MAX - line;
        let at = format!("{text}:{line}:{column}");
        match i/8{
            0=>report!("../src/style/roles/session.rs","exact: a role resolved at {at} with no session bound while several live on this thread: the newest installed one's (LLP 1121 stage 5)"),
            1=>report!("../src/style/wide/reclaim.rs","exact: the wide colour table is full ({WIDE_CAP} colours held); {text} refused, and the row keeps its value (LLP 1121 stage 4)"),
            2=>report!("../src/style/wide/reclaim.rs","exact: wide colour {id:#06x} read after its slot was reclaimed: a holder its mark missed (LLP 1121 stage 4)"),
            _=>diagnostic(format_args!("{text}"))
        }
        return;
    }
    for i in 0..32 {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(i.to_string())
            .output()
            .unwrap();
        assert!(out.status.success() && out.stdout.is_empty() && out.stderr.ends_with(b"\n"));
        let s = cases[i % 8];
        print!("{:02x}{:02x}", i / 8, s.len());
        for b in ids[i % 8]
            .to_le_bytes()
            .into_iter()
            .chain(s.bytes())
            .chain(out.stderr)
        {
            print!("{b:02x}")
        }
        println!();
    }
}
