// The extracted Rust tests below see only tracing wrappers around the reference.
use reference::BuildMode;
use std::sync::atomic::{AtomicUsize, Ordering};
static CASE: AtomicUsize = AtomicUsize::new(0);

fn literal(s: &[u8]) -> String {
    let mut out = String::from("b\"");
    for &b in s {
        if matches!(b, 32..=126) && b != 34 && b != 92 {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out.push('"');
    out
}

#[derive(Default)]
struct PublicEnv(reference::PublicEnv);
impl PublicEnv {
    fn new() -> Self {
        Self::default()
    }
    fn try_from_pairs<K: Into<String>, V: Into<String>>(
        pairs: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Self, reference::BuildError> {
        let mut env = Self::new();
        for (key, val) in pairs {
            env.insert(key, val)?;
        }
        Ok(env)
    }
    fn keys(&self) -> impl Iterator<Item = &str> {
        self.0.keys()
    }
    fn packed(&self) -> Vec<u8> {
        let args = reference::define_args(BuildMode::Release, &self.0);
        let mut rows = Vec::new();
        for (key, arg) in self.keys().zip(&args[1..]) {
            let v = arg.split_once('=').unwrap().1;
            rows.push(key.len() as u8);
            rows.extend((v.len() as u16).to_le_bytes());
            rows.extend(key.bytes());
            rows.extend(v.bytes());
        }
        rows
    }
    fn insert(
        &mut self,
        key: impl Into<String>,
        val: impl Into<String>,
    ) -> Result<(), reference::BuildError> {
        let (key, val) = (key.into(), val.into());
        let before = self.packed();
        let result = self.0.insert(&key, &val);
        let after = self.packed();
        let status = match &result {
            Ok(()) => after.len() as i64,
            Err(e) => {
                assert_eq!(e.code(), "contract-ts-public-env");
                assert_eq!(before, after);
                if e.message.contains("4096") {
                    -2
                } else {
                    -1
                }
            }
        };
        let id = CASE.fetch_add(1, Ordering::Relaxed);
        println!("fn test_set{id}()->bool:\n  facets no_gc, fuel\n  var buf:FixedArray[u8,{}]=fixed_new()",after.len().max(1));
        println!(
            "  let n=ts_insert(data:{},key:{},value:{},edit dst:buf.as_mut_slice())",
            literal(&before),
            literal(key.as_bytes()),
            literal(val.as_bytes())
        );
        println!("  if n!={status}: return false");
        if result.is_ok() {
            let mut pos = 0;
            for k in self.keys() {
                let start = pos;
                pos += 3 + k.len() + u16::from_le_bytes([after[pos + 1], after[pos + 2]]) as usize;
                println!(
                    "  if ts_key(data:buf.as_slice(),p:{start})!={}: return false",
                    ((pos as u64) << 32) + k.len() as u64
                );
            }
            println!("  if ts_key(data:buf.as_slice(),p:{pos})!=0: return false");
            println!("  return buf.as_slice().eq_at(0,{})", literal(&after));
        } else {
            let message = result.as_ref().unwrap_err().message.as_bytes();
            println!("  var msg:FixedArray[u8,{}]=fixed_new()", message.len());
            println!(
                "  if ts_env_error(status:n,edit dst:msg.as_mut_slice())!={}: return false",
                message.len()
            );
            println!("  return msg.as_slice().eq_at(0,{})", literal(message));
        }
        result
    }
}
fn define_args(mode: BuildMode, env: &PublicEnv) -> Vec<String> {
    let args = reference::define_args(mode, &env.0);
    let id = CASE.fetch_add(1, Ordering::Relaxed);
    let expected = args.join("\0");
    let dev = matches!(mode, BuildMode::Development { .. });
    println!(
        "fn test_args{id}()->bool:\n  facets no_gc, fuel\n  var buf:FixedArray[u8,{}]=fixed_new()",
        expected.len()
    );
    println!(
        "  let n=ts_define(data:{},dev:{dev},edit dst:buf.as_mut_slice())",
        literal(&env.packed())
    );
    println!(
        "  return n=={} and buf.as_slice().eq_at(0,{})",
        expected.len(),
        literal(expected.as_bytes())
    );
    args
}
fn main() {
    println!("from \"define.lsrk\" import ts_insert, ts_define, ts_key, ts_env_error");
    define_args_are_mode_specific_sorted_json_literals();
    public_env_bounds_and_replacement_are_atomic();
    seeded_public_env_refuses_reserved_bare_process_and_invalid_keys();
    let mut map = PublicEnv::new();
    for k in [
        "A",
        "Z",
        "B",
        "_",
        "a0",
        "b9",
        "z",
        "A",
        "Aa",
        "process_",
        "NODE_ENV1",
    ] {
        map.insert(k, "\0\u{8}\x0c\r\n\t🦀").unwrap();
    }
    define_args(BuildMode::Release, &map);
    for k in ["@", "[", "\x60", "{", "A/", "A:", "a[", "a@", "a{"] {
        let _ = map.insert(k, "");
    }
    let mut seed = 57u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let _ = PublicEnv::new().insert(format!("{}{}", (seed % 128) as u8 as char, seed), "v");
    }
}
