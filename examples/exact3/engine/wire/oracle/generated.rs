// Compile the original build script verbatim in a child module. Intercept
// only its file reads/writes and the cargo rerun directive.
include!(concat!(env!("K_WORK"), "/generator/generator.rs"));
use std::cell::RefCell;
thread_local! {
    static INPUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static OUT: RefCell<[String;2]> = RefCell::new(Default::default());
}
macro_rules! println {
    ($s:literal) => {
        assert_eq!($s, "cargo:rerun-if-changed=tables/actor_v2.toml")
    };
}
mod reference {
    // INSERT UNMODIFIED BUILD SCRIPT
    mod std {
        pub use ::std::{collections, env, fmt, path};
        pub mod fs {
            use ::std::{path::PathBuf, string::FromUtf8Error};
            pub fn read_to_string(path: &str) -> Result<String, FromUtf8Error> {
                assert_eq!(path, "tables/actor_v2.toml");
                crate::INPUT.with(|src| String::from_utf8(src.borrow().clone()))
            }
            pub fn write(path: PathBuf, value: String) -> Result<(), ()> {
                let i = match path.file_name().unwrap().to_str().unwrap() {
                    "wire.mjs" => 0,
                    "wire.rs" => 1,
                    _ => unreachable!(),
                };
                crate::OUT.with(|out| out.borrow_mut()[i] = value);
                Ok(())
            }
        }
    }
    pub fn run() {
        main()
    }
}
fn main() {
    std::env::set_var("OUT_DIR", ".");
    let hook = std::panic::take_hook();
    let mut seed = 735721u64;
    let mut events = Vec::new();
    let mut text = Vec::new();
    let mut order = Vec::new();
    let mut dst = vec![0; 32768];
    let mut accepted = 0;
    let mut refused = 0;
    let mut checked = 0;
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let k = (seed >> 32) as usize;
        let ty = ["u8", "u16", "u32", "u64", "bool", "bytes", "text"][k % 7];
        let mut name = [
            "One",
            "Two",
            "三",
            "\\\"",
            "\\u0000",
            "a-b",
            "a.b",
            "\\n",
            "\\U0001f600",
            "\\u0300",
        ][k / 7 % 10]
            .to_owned();
        let mut extra = [
            "",
            "# note",
            "k=[[],[{nested=true}]]",
            "str='''a\nb'''",
            "x=1979-05-27",
            "a.b.c=[1,2,3,]",
        ][k / 70 % 6]
            .to_owned();
        if i == 0 {
            name = "A".repeat(65536);
        }
        if i == 1 {
            extra = format!("x={}0{}", "[".repeat(140), "]".repeat(140));
        }
        if i == 2 {
            extra = format!("x=[{}]", "0,".repeat(5000));
        }
        let fields = match k / 420 % 4 {
            0 => "[]".to_owned(),
            1 => format!("[\"x:{ty}\",\n'v:bool',]"),
            2 => format!("[\"\"\"x:{ty}\"\"\"]"),
            _ => format!("[\"k{seed}:{ty}\"]"),
        };
        let mut input=format!("{extra}\nprotocol={{version={},max_payload={},max_text=0xff,max_depth=64,max_alloc_bytes=1_024,max_items=0b101}}\nenum.E=[\"{name}\",\"A\",\"{name}\",\"B\"]\nenvelope.fields={fields}\n[message.\"{name}\"]\nid={}\nfields={fields}\n",seed as i64,k,k as i32).into_bytes();
        if k & 256 != 0 {
            input = String::from_utf8(input)
                .unwrap()
                .replace('\n', "\r\n")
                .into_bytes();
        }
        match i % 16 {
            5 => input.push(0xff),
            6 => input.extend_from_slice(b"id=3\n"),
            7 => input.truncate(k % input.len()),
            8 => {
                let n = (k / 256) % input.len();
                input[n] = (i / 16) as u8;
            }
            9 => input.extend_from_slice(b"[message.Bad]\nid=1\nfields=['x:i32']"),
            10 => input.extend_from_slice(b"[message.Bad]\nid=1\nfields=[false]"),
            11 => input.push((i / 16 % 32) as u8),
            _ => {}
        }
        INPUT.with(|v| v.borrow_mut().clone_from(&input));
        std::panic::set_hook(Box::new(|_| {}));
        let ok = std::panic::catch_unwind(reference::run).is_ok();
        let _ = std::panic::take_hook();
        if ok {
            accepted += 1;
        } else {
            refused += 1;
        }
        events.resize(16 * (input.len() + 2), 0);
        text.resize(input.len(), 0);
        order.resize(input.len(), 0);
        OUT.with(|out|{
            for (idx,want) in out.borrow().iter().enumerate(){
                if ok && dst.len()<=want.len(){dst.resize(want.len()+1,0);}
                let n=ffi::wire_generate_with(&input,idx as u32+1,&mut events,&mut text,&mut order,&mut dst)
                    .unwrap_or_else(|err|panic!("trap {err:?} at {i} input {input:?}")) as usize;
                if ok && (n==0 || &dst[..n]!=want.as_bytes()) || !ok && n!=0 {
                    let pos=dst[..n].iter().zip(want.bytes()).position(|(x,y)|*x!=y).unwrap_or(n);
                    panic!("case {i} output {idx} Rust accepted {ok} lengths {} vs {n}, byte {pos}, input {input:?}",want.len());
                }
            }
        });
        checked += 1;
    }
    std::panic::set_hook(hook);
    std::println!("{checked} generated TOML inputs matched both build outputs ({accepted} accepted, {refused} refused)");
}
