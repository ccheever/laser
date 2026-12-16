
// Compare actual Rust panic text, including the two sides of assert_eq!.
// This module is appended to both observer binaries, never to the tests.
mod parameter_observer {
    use super::*;
    #[derive(Clone, Copy, PartialEq, Debug, Data)]
    struct Probe {
        curve: u32,
    }
    impl Effect for Probe {
        const NAME: &'static str = "Probe";
        const WGSL: &'static str = ToneMap::WGSL;
        const FIELDS: &'static [SnippetField] = ToneMap::FIELDS;
        fn parameters(&self, p: &mut Parameters) {
            for _ in 0..self.curve {
                p.f32(0.0);
            }
        }
    }
    components! { looks: [Probe,] }
    pub fn run() {
        let save = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        for (a,b,reason) in [
            (1,1,"ok"),
            (0,1,"must classify every parameter field"),
            (8,0,"must classify every parameter field"),
            (1,0,"an effect's fields are fixed"),
            (1,8,"an effect's fields are fixed"),
            (0,9,"at most eight parameter fields"),
            (9,1,"at most eight parameter fields"),
        ] {
            let result=std::panic::catch_unwind(|| {
                let s=ShaderSnippet::new::<Probe>(Probe::NAME, Probe::WGSL, Probe::FIELDS);
                encoded(&s,&Probe{curve:a},&Probe{curve:b})
            });
            let text=match result {
                Ok(v)=>{assert_eq!(v.len(),PAYLOAD_BYTES); "ok".to_owned()},
                Err(e)=>e.downcast_ref::<String>().cloned().unwrap_or_else(||
                    e.downcast_ref::<&str>().unwrap().to_string()),
            };
            if !text.contains(reason) { eprintln!("unexpected {a} {b}: {text}"); }
            assert!(text.contains(reason),"{a} {b}: {text}");
            eprintln!("parameter {a} {b} {text:?}");
        }
        std::panic::set_hook(save);
    }
}
