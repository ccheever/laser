// Wrap the reference at its call sites. Its private Reader routines remain
// available because this harness is a child module in the scratch build.
use super::*;
mod expected;
mod fields;
use expected::Expected;
use fields::Fields;
mod extra;
#[path = "../socket_tests.rs"]
mod socket_tests;
#[path = "../tests.rs"]
mod tests;

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    if bytes.len() > 65536 {
        return format!("@{}", bytes.len());
    }
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}
fn record(kind: &str, mode: u32, a: Fields, b: &[u8], answer: &str) {
    use std::io::Write;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("LABI_LOG").unwrap())
        .unwrap();
    let words = a.f.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    writeln!(
        log,
        "{} {kind} {mode} {} {} {} {}",
        std::thread::current().name().unwrap(),
        hex(&words),
        hex(&a.b),
        hex(b),
        hex(answer.as_bytes())
    )
    .unwrap();
}
fn encoded(mode: u32, a: Fields, res: &Result<Vec<u8>, String>) {
    match res {
        Ok(b) => record("E", mode, a, b, ""),
        Err(e) => record("E", mode, a, &[], e),
    }
}
fn read_result(r: &mut Reader<'_>) -> Result<Result<Answer, DataError>, String> {
    let b = r.clone().bytes(r.remaining()).unwrap();
    let a = super::read_result(r);
    record(
        "D",
        7,
        Fields::default(),
        b,
        a.as_ref().err().map_or("", String::as_str),
    );
    if let Ok(answer) = &a {
        let mut e = Expected::default();
        e.answer(answer);
        e.record(7)
    }
    record(
        "R",
        7,
        Fields::default(),
        &[],
        &format!("{a:?} {}", r.position()),
    );
    a
}
fn read_outcome(r: &mut Reader<'_>) -> Result<Outcome, String> {
    let b = r.clone().bytes(r.remaining()).unwrap();
    let a = super::read_outcome(r);
    record(
        "D",
        8,
        Fields::default(),
        b,
        a.as_ref().err().map_or("", String::as_str),
    );
    if let Ok(o) = &a {
        let mut e = Expected::default();
        e.outcome(o);
        e.record(8)
    }
    record(
        "R",
        8,
        Fields::default(),
        &[],
        &format!("{a:?} {}", r.position()),
    );
    a
}
fn encode_result(w: &mut Writer, result: Result<Answer, DataError>) {
    let mut a = Fields::default();
    a.answer(&result);
    let mut tmp = Writer::default();
    super::encode_result(&mut tmp, result);
    let b = tmp.into_vec();
    record("E", 7, a, &b, "");
    w.bytes(&b);
}
fn encode_outcome(w: &mut Writer, o: &Outcome) {
    let mut a = Fields::default();
    a.outcome(o);
    let mut tmp = Writer::default();
    super::encode_outcome(&mut tmp, o);
    let b = tmp.into_vec();
    record("E", 8, a, &b, "");
    w.bytes(&b);
}
fn call_request(
    t: Option<Target>,
    s: &Store,
    n: &str,
    v: &[Value],
    o: Option<&Outcome>,
) -> Result<Vec<u8>, String> {
    let r = super::call_request(t, s, n, v, o);
    encoded(0, Fields::call(t, s, n, v, o), &r);
    if let Ok(b) = &r {
        record("D", 0, Fields::default(), b, "");
        Expected::request(t, s, n, v, o);
    }
    r
}
fn call_reply(b: &[u8], s: &mut Store) -> Result<Answer, DataError> {
    let keys = Fields::keys(s);
    let r = super::call_reply(b, s);
    let mut why = "";
    if let Err(DataError::Unavailable(e)) = &r {
        let mut w = Writer::default();
        super::encode_result(&mut w, r.clone());
        if !e.starts_with("InvalidStateError:") && !b.ends_with(&w.into_vec()) {
            why = e
        }
    }
    record("D", 4, keys, b, why);
    if why.is_empty()
        && !matches!(&r,Err(DataError::Unavailable(m)) if m.starts_with("InvalidStateError:"))
    {
        let mut e = Expected::default();
        e.answer(&r);
        e.record(4)
    }
    record(
        "R",
        4,
        Fields::default(),
        &[],
        &format!(
            "{r:?} {} {} {:?}",
            s.reads(),
            s.entropy_draws(),
            s.staged_sockets()
        ),
    );
    r
}
fn metadata_reply(b: &[u8]) -> Result<(String, String), String> {
    let r = super::metadata_reply(b);
    record(
        "D",
        2,
        Fields::default(),
        b,
        r.as_ref().err().map_or("", String::as_str),
    );
    if let Ok((id, g)) = &r {
        let mut e = Expected::default();
        e.text(id);
        e.text(g);
        e.record(2)
    }
    r
}
fn unit_reply(b: &[u8]) -> Result<(), String> {
    let r = super::unit_reply(b);
    record(
        "D",
        3,
        Fields::default(),
        b,
        r.as_ref().err().map_or("", String::as_str),
    );
    r
}
fn overlay_request(n: &str, v: &[Value], ans: &Value, w: &[Write<'_>]) -> Result<Vec<u8>, String> {
    let r = super::overlay_request(n, v, ans, w);
    encoded(9, Fields::overlay(n, v, ans, w), &r);
    r
}
fn overlay_reply(b: &[u8]) -> Result<Option<Overlaid>, DataError> {
    let r = super::overlay_reply(b);
    let why = match &r {
        Err(DataError::Interface(e)) => e.as_str(),
        _ => "",
    };
    record("D", 5, Fields::default(), b, why);
    if why.is_empty() {
        let mut e = Expected::default();
        match &r {
            Ok(None) => e.number(0),
            Ok(Some(o)) => {
                e.number(1);
                e.value(&o.value);
                e.number(o.keep.len() as u64);
                for id in &o.keep {
                    e.number(*id)
                }
            }
            Err(DataError::Unavailable(s)) => {
                e.number(2);
                e.text(s)
            }
            Err(DataError::UnknownSource(s)) => {
                e.number(3);
                e.text(s)
            }
            _ => unreachable!(),
        }
        e.record(5)
    }
    record("R", 5, Fields::default(), &[], &format!("{r:?}"));
    r
}
struct Session<D>(super::Session<D>);
impl<D: DataSource> Session<D> {
    fn new(d: D) -> Self {
        Self(super::Session::new(d))
    }
    fn output(&self) -> &[u8] {
        self.0.output()
    }
    fn dispatch(&mut self, b: &[u8]) -> Result<(), String> {
        let r = self.0.dispatch(b);
        record(
            "D",
            0,
            Fields::default(),
            b,
            r.as_ref().err().map_or("", String::as_str),
        );
        record("R", 0, Fields::default(), self.output(), "");
        r
    }
    fn draw(&mut self, slots: &mut draw::Recorders, b: &[u8]) -> Result<(), String> {
        let r = self.0.draw(slots, b);
        record(
            "D",
            1,
            Fields::default(),
            b,
            r.as_ref().err().map_or("", String::as_str),
        );
        record("R", 1, Fields::default(), self.output(), "");
        r
    }
}
mod draw {
    use super::*;
    pub use crate::draw::Recorders;
    pub fn draw_request(req: &exact_data_seam::DrawRequest<'_>) -> Result<Vec<u8>, String> {
        let r = crate::draw::draw_request(req);
        encoded(1, Fields::draw(req), &r);
        if let Ok(b) = &r {
            record("D", 1, Fields::default(), b, "");
            Expected::draw(req);
        }
        r
    }
    pub fn read_draw_reply(b: &[u8]) -> Result<exact_data_seam::DrawReply, String> {
        let r = crate::draw::read_draw_reply(b);
        record(
            "D",
            6,
            Fields::default(),
            b,
            r.as_ref().err().map_or("", String::as_str),
        );
        if let Ok(d) = &r {
            let mut e = Expected::default();
            e.number(d.lists.len() as u64);
            for list in &d.lists {
                e.text(list)
            }
            e.number(d.wants_frame.into());
            e.optional(d.error.as_deref());
            e.record(6)
        }
        r
    }
}
