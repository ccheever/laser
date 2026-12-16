#[derive(Clone, Copy, Debug)]
struct Span {
    line: u32,
    col: u32,
    end_col: u32,
}

fn observed(f: impl FnOnce() -> [u32; 2] + std::panic::UnwindSafe) -> Result<[u32; 2], String> {
    std::panic::catch_unwind(f).map_err(|e| {
        if let Some(s) = e.downcast_ref::<&str>() {
            (*s).into()
        } else {
            *e.downcast::<String>().unwrap()
        }
    })
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut cases = 0;
    let mut panics = 0;
    for text in ["", "a\n", "a\nλ\nb"] {
        let coords = [0, 1, 2, 3, u32::MAX - 2, u32::MAX - 1, u32::MAX];
        for line in coords {
            for col in coords {
                for end_col in coords {
                    let span = Span { line, col, end_col };
                    let expected = observed(|| Stock::range(text, span));
                    let actual = observed(|| Adapter::range(text, span));
                    if expected != actual {
                        eprintln!("{text:?} {span:?} Rust {expected:?} adapter {actual:?}");
                        std::process::exit(1);
                    }
                    cases += 1;
                    panics += i32::from(actual.is_err());
                }
            }
        }
    }
    println!("{cases} {panics}");
}
