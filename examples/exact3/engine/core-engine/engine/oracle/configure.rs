struct Host { native_button_sizing: bool }
struct Window { rooted: bool }
struct Sites { back_guards: bool, portable_symbols: bool }
struct View { sites: Sites }
struct Session(u8);
impl Session {
    fn set_native_button_sizing(&mut self, value: bool) {
        assert_eq!(self.0, 0);
        self.0 = 1 + value as u8;
    }
}
#[derive(Debug)]
struct Refusal;
struct Probe {
    host: Host,
    window: Window,
    view: View,
    session: Option<Session>,
    opened: u8,
}

impl Probe {
    fn open(&mut self, url: &str) -> Result<String, Refusal> {
        assert_eq!(self.opened, 0);
        self.opened = 3 + self.window.rooted as u8;
        match url {
            "/yes" => Ok(url.into()),
            "/no" => Err(Refusal),
            other => panic!("unexpected open {other}"),
        }
    }

    // METHODS
}

fn main() {
    for old in 0u8..16 {
        for flags in 0u8..8 {
            for op in 0..5 {
                let enabled = flags & 1 != 0;
                let session = flags & 2 != 0;
                let refuse = flags & 4 != 0;
                let mut probe = Probe {
                    host: Host { native_button_sizing: old & 1 != 0 },
                    window: Window { rooted: old & 2 != 0 },
                    view: View { sites: Sites {
                        back_guards: old & 4 != 0,
                        portable_symbols: old & 8 != 0,
                    }},
                    session: session.then_some(Session(0)),
                    opened: 0,
                };
                match op {
                    0 => probe.set_native_button_sizing(enabled),
                    1 => probe.set_rooted(enabled),
                    2 => {
                        let url = if refuse { "/no" } else { "/yes" };
                        let answer = probe.open_rooted(url);
                        if refuse { assert!(answer.is_err()); } else { assert_eq!(answer.unwrap(), url); }
                    }
                    3 => probe.select_back_guards().unwrap(),
                    4 => probe.set_portable_symbols(enabled),
                    _ => unreachable!(),
                }
                let after = probe.host.native_button_sizing as u8
                    | ((probe.window.rooted as u8) << 1)
                    | ((probe.view.sites.back_guards as u8) << 2)
                    | ((probe.view.sites.portable_symbols as u8) << 3);
                let sizing = probe.session.map_or(0, |s| s.0);
                println!("[{old},{flags},{op},{},{after},{sizing},{}]",
                         cfg!(exact_canvas_images) as u8, probe.opened);
            }
        }
    }
}
