use exact_engine_wire::*;
fn key(s: &str) -> u32 {
    ["bytes", "text", "alloc", "items", "depth", "strings"]
        .iter()
        .position(|x| *x == s)
        .unwrap() as u32
        + 1
}
fn budget_result(r: Result<(), BudgetError>) -> (u32, usize, usize) {
    match r {
        Ok(()) => (0, 0, 0),
        Err(e) => (
            key(e
                .field
                .trim_start_matches("max_")
                .trim_end_matches("_bytes")),
            e.value,
            e.limit,
        ),
    }
}
fn one(b: &DecodeBudget, k: &str, n: usize, rem: usize) -> Result<(), BudgetError> {
    let (r, limit) = match k {
        "bytes" => (b.check_bytes(n), b.max_bytes),
        "text" => (b.check_text(n), b.max_text),
        "alloc" => (b.check_alloc(n, rem), b.max_alloc_bytes),
        "items" => (b.check_items(n, rem), b.max_items),
        _ => (b.check_depth(n), b.max_depth),
    };
    let (code, value, cap) = budget_result(r);
    println!("\tif not wire_expect(r: wire_check(field: {}, value: {n}, remaining: {rem}, limit: {limit}), code: {code}, value: {value}, cap: {cap}): return false",key(k));
    r
}
struct Trace {
    t: CumulativeBudget,
    log: Vec<u8>,
}
impl Trace {
    fn new() -> Self {
        Self {
            t: CumulativeBudget::sandboxed_widget(),
            log: vec![],
        }
    }
    fn push(&mut self, f: u64, n: usize, rem: usize) -> Result<(), BudgetError> {
        let r = match f {
            1 => self.t.charge_bytes(n),
            3 => self.t.charge_alloc(n, rem),
            4 => self.t.charge_items(n, rem),
            5 => self.t.enter_depth(),
            6 => self.t.charge_string(n, rem),
            _ => {
                self.t.exit_depth();
                Ok(())
            }
        };
        let (c, v, l) = budget_result(r);
        for x in [
            f,
            n as _,
            rem as _,
            c as _,
            v as _,
            l as _,
            self.t.alloc_used() as _,
            self.t.items_used() as _,
            self.t.strings_used() as _,
        ] {
            self.log.extend(x.to_le_bytes());
        }
        r
    }
    fn charge_alloc(&mut self, n: usize, r: usize) -> Result<(), BudgetError> {
        self.push(3, n, r)
    }
    fn charge_string(&mut self, n: usize, r: usize) -> Result<(), BudgetError> {
        self.push(6, n, r)
    }
    fn charge_items(&mut self, n: usize, r: usize) -> Result<(), BudgetError> {
        self.push(4, n, r)
    }
    fn enter_depth(&mut self) -> Result<(), BudgetError> {
        self.push(5, 0, 0)
    }
    fn exit_depth(&mut self) {
        self.push(7, 0, 0).unwrap()
    }
}
fn bytes(x: &[u8]) -> String {
    x.iter().map(|b| format!("\\x{b:02x}")).collect()
}
impl Drop for Trace {
    fn drop(&mut self) {
        println!(
            "\tif not wire_replay_trace(b\"{}\"): return false",
            bytes(&self.log)
        )
    }
}
fn owner(n: u8) -> Result<OwnerLife, WireError> {
    let r = OwnerLife::decode(n);
    let code = if r.is_ok() { 0 } else { 11 };
    println!("\tif not wire_expect(r: wire_variant(group: 2, value: {n}), code: {code}, value: {n}, cap: {}): return false",if code==0{0}else{2});
    r
}
fn frame(s: &[u8], msg: bool, e: Option<&WireError>) {
    let (code, value, cap) = match e {
        None => (0, 0, 0),
        Some(WireError::Budget(err)) => budget_result(Err(*err)),
        Some(WireError::VersionDisagreement { expected, got }) => (7, *got as _, *expected as _),
        Some(WireError::Truncated) => (8, 0, 0),
        Some(WireError::TrailingBytes { remaining }) => (9, *remaining, 0),
        Some(WireError::UnknownMessage(id)) => (10, *id as _, 0),
        Some(WireError::InvalidBool(x)) => (12, *x as _, 0),
        Some(WireError::InvalidUtf8) => (13, 0, 0),
        _ => panic!(),
    };
    println!("\tif not wire_replay_frame(s: b\"{}\", msg: {msg}, code: {code}, value: {value}, cap: {cap}): return false",bytes(s));
}
fn decode_env(s: &[u8], b: &DecodeBudget) -> Result<Envelope, WireError> {
    let r = Envelope::decode(s, b);
    frame(s, false, r.as_ref().err());
    r
}
fn decode_msg(s: &[u8], b: &DecodeBudget) -> Result<Message, WireError> {
    let r = Message::decode(s, b);
    frame(s, true, r.as_ref().err());
    r
}
fn main() {
    harvest();
    println!("pub fn test_wire_seed() -> bool:");
    let b = DecodeBudget::default();
    // Keep items distinct from allocation through exact capacity and retry.
    {
        let mut t = Trace::new();
        t.charge_items(3, 3).unwrap();
        t.charge_alloc(262_143, 4096).unwrap();
        t.charge_alloc(2, 1).unwrap_err();
        t.charge_string(1, 1).unwrap();
        t.charge_alloc(1, 1).unwrap_err();
    }
    let mut seed = 2227u64;
    {
        let mut t = Trace::new();
        for i in 0..32 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let x = Message::GrantCredit(GrantCredit {
                stream_id: seed,
                add_items: seed as u32,
                add_bytes: (seed >> 32) as u32,
            })
            .encode()
            .unwrap();
            let _ = decode_msg(&x, &b);
            let _ = decode_msg(&x[..i % x.len()], &b);
            let _ = t.push(
                [1, 3, 4, 5, 6, 7][i % 6],
                seed as usize % 5000,
                seed as usize % 256,
            );
        }
        let _ = t.push(6, 65, 1);
        let _ = t.push(6, 64, 1);
    }
    let _ = one(&b, "alloc", usize::MAX, usize::MAX);
    let wide = DecodeBudget { max_alloc_bytes: usize::MAX, ..b };
    let last = usize::MAX / 64;
    for rem in [last - 1, last, last + 1] {
        for n in [last * 64, last * 64 + 1, usize::MAX - 10, usize::MAX] {
            let _ = one(&wide, "alloc", n, rem);
        }
    }
    println!("\treturn true");
}
