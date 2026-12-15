// Exercise the stock trait (including its default answer) and real snapshot.
use exact_data_seam::{failure::FailureCode, Answer, DataError, DataSource, Request, Store, Value};

struct Query;
impl DataSource for Query {
    fn query(&mut self, source: &str, args: &[Value]) -> Result<Value, DataError> {
        assert_eq!(source, "test");
        Ok(args[0].clone())
    }
}

struct App(u32);
impl DataSource for App {
    fn ready(&self) -> bool { self.0 != 5 }

    fn query(&mut self, _: &str, _: &[Value]) -> Result<Value, DataError> {
        unreachable!()
    }

    fn answer(&mut self, s: &mut Store, source: &str, args: &[Value]) -> Result<Answer, DataError> {
        assert_eq!((source, args[0].text(), s.clock_ms()), ("test", "arg", 0.0));
        match self.0 {
            1 => {
                for key in ["exact.state.x", "exact.kept.x", "exact.presence.x", "missing", "bad"] {
                    assert!(s.read(key).unwrap().is_none());
                }
                s.observe_external_read();
                s.observe_entropy();
                s.observe_entropy();
                Ok(Answer::Now(Value::str(s.read("k").unwrap().unwrap())))
            }
            2 => Ok(Answer::Later(Request::get("https://example.test"))),
            3 => Err(DataError::DeferredAtBake { message: "defer".into(), warning: true }),
            4 => {
                assert!(s.read("locked").is_err());
                Err(DataError::Failed(FailureCode::Storage, "locked".into(), "E".into()))
            }
            6 => Err(DataError::UnknownSource(source.into())),
            7 => Err(DataError::BadArguments("args".into())),
            8 => Err(DataError::Unavailable("down".into())),
            9 => Err(DataError::Interface("trap".into())),
            10 => Err(DataError::Overrun("limit".into())),
            _ => unreachable!(),
        }
    }
}

fn main() {
    let mut s = Store::new("secret.keep k\nsecret.keep locked user-presence\nsecret.keep bad", [
        ("k".into(), b"old".to_vec()), ("locked".into(), b"secret".to_vec()), ("bad".into(), vec![255]),
    ]);
    for case in 0..=10 {
        let mut app = App(case);
        let data: &mut dyn DataSource = if case == 0 { &mut Query } else { &mut app };
        let (r, d) = (s.reads(), s.entropy_draws());
        s.set_clock_ms(0.0);
        let call = data.ready().then(|| data.answer(&mut s, "test", &[Value::str("arg")]));
        let (kind, text, reason, code, warn) = match call {
            None => (5, String::new(), String::new(), 0, false),
            Some(Ok(Answer::Now(v))) => (1, v.text().to_owned(), String::new(), 0, false),
            Some(Ok(Answer::Later(req))) => (2, req.url, String::new(), 0, false),
            Some(Err(DataError::DeferredAtBake {message,warning})) => (3,message,String::new(),0,warning),
            Some(Err(DataError::Failed(c,msg,why))) =>
                (4,msg,why,1 + FailureCode::ALL.iter().position(|x| *x == c).unwrap(),false),
            Some(Err(e)) => {
                let (k,msg) = match e {
                    DataError::UnknownSource(m) => (6,m),
                    DataError::BadArguments(m) => (7,m),
                    DataError::Unavailable(m) => (8,m),
                    DataError::Interface(m) => (9,m),
                    DataError::Overrun(m) => (10,m),
                    _ => unreachable!(),
                };
                (k,msg,String::new(),0,false)
            }
        };
        let (reads,draws) = (s.reads()-r,s.entropy_draws()-d);
        for ph in [false,true] {
            if ph && !(2..=5).contains(&kind) { continue; }
            let mut flags = match (kind,ph) { (1,_) => 1, (4,true) => 2, (_,true) => 6, _ => 64 };
            if reads > 0 { flags |= 8; }
            if draws > 0 { flags |= 16; }
            if warn { flags |= 32; }
            println!("case: {case},ph: {ph},kind: {kind},text: b{text:?},why: b{reason:?},code: {code},flags: {flags},reads: {reads},draws: {draws}");
        }
    }
}
