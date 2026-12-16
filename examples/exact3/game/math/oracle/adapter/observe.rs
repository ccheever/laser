// Test-only linkage. A change is made *after* a successful native call.
// The ordinary Cargo builds never link these instruments.
use std::sync::Mutex;
static CHANGE: Mutex<&str> = Mutex::new("");

pub(super) fn change(symbol: &str) -> bool {
    *CHANGE.lock().unwrap() == symbol
}

fn layout<T: Data>() -> (u64, String, Vec<String>) {
    let Shape::Record(s) = T::shape() else { panic!() };
    (s.id, s.name.into(), s.fields.iter().map(|f| f.name.to_string()).collect())
}
fn about<T: Data>() -> (String,bool,usize) {
    let About::Record(name, fields) = T::about() else { panic!() };
    (name.into(), fields.form == Form::Named, fields.fields.len())
}
fn default_bytes_of<T: Data>(tag: usize) -> Vec<u8> {
    let About::Record(_, fields) = T::about() else { panic!() };
    let mut w = Writer::new();
    (fields.fields[tag].default.unwrap())(&mut w);
    w.as_bytes().to_vec()
}
mod sampling { include!(concat!(env!("O"), "/sampling.rs")); }
mod ramp {
    exact_game_math::shader_fns! {
        fn ramp_height(rise: f32, x: f32) -> f32 {
            if x <= 0.0f32 { return 0.0f32; }
            return rise * min(x, 1.0f32);
        }
    }
}

pub fn compare(i: usize, entry: fn(usize) -> String) -> bool {
    let (label, symbols) = ENTRIES[i];
    let expected = reference(i);
    let got = entry(i);
    assert_eq!(got, expected, "{label} disagreed with Rust");
    let mut ok = true;
    for symbol in symbols {
        *CHANGE.lock().unwrap() = symbol;
        let changed = entry(i);
        *CHANGE.lock().unwrap() = "";
        if changed == expected {
            eprintln!("unused K result {label} {symbol}");
            ok = false;
        }
    }
    ok
}

fn generated(name: &str) -> Vec<u8> {
    let mut value = None;
    materialize(|key, bytes| {
        if key == name {
            assert!(value.replace(bytes.to_vec()).is_none());
        }
    });
    value.unwrap()
}

fn child_of<T: Data>(tag: usize) -> (String, bool) {
    let About::Record(_, fields) = T::about() else { panic!() };
    let About::Record(name, child) = (fields.fields[tag].about)() else { panic!() };
    (name.into(), child.form == Form::Named)
}
