use std::hint::black_box;

#[allow(dead_code)]
mod k {
    include!(env!("K_BINDINGS"));
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let f: fn(&str) -> bool = if mode == "k" {
        |s| k::cp_native_tables_appkit_settings_shortcut(s.as_bytes()).unwrap()
    } else {
        exact_core_plan::native_tables::appkit_settings_shortcut
    };
    let keys = [
        "",
        "other ctrl+x",
        "cmd+,",
        "option+space\u{2002}MeTa+CoMmA",
        "Cmd+Enter ctrl+c command+,",
        "meta++comma",
    ];
    let mut n = 0;
    let start = std::time::Instant::now();
    for _ in 0..50000 {
        for s in keys {
            n += black_box(f)(black_box(s)) as u32;
        }
    }
    assert_eq!(n, 150000);
    println!("{} {n}", start.elapsed().as_nanos());
}
