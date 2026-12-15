// Project decoded values from the reference into comparable scalars and
// byte strings. Offsets and allocation identities need not match.
use super::*;

#[derive(Default)]
pub(super) struct Expected {
    mask: Vec<u8>,
    data: Fields,
}
impl Expected {
    pub fn record(self, mode: u32) {
        super::record("A", mode, self.data, &self.mask, "");
    }
    pub fn number(&mut self, n: u64) {
        self.mask.push(0);
        self.data.word(n)
    }
    pub fn text(&mut self, s: impl AsRef<[u8]>) {
        self.mask.push(1);
        self.data.bytes(s)
    }
    pub fn optional(&mut self, s: Option<&str>) {
        if let Some(s) = s {
            self.text(s)
        } else {
            self.number(u64::MAX)
        }
    }
    pub fn value(&mut self, v: &Value) {
        self.text(v.to_bytes())
    }
    fn pairs(&mut self, x: &[(String, String)]) {
        self.number(x.len() as u64);
        for (k, v) in x {
            self.text(k);
            self.text(v)
        }
    }
    pub fn outcome(&mut self, o: &Outcome) {
        match o {
            Outcome::Response(r) => {
                self.number(0);
                self.number(r.status.into());
                self.pairs(&r.headers);
                self.text(&r.body)
            }
            Outcome::Storage(b) => {
                self.number(5);
                self.text(b)
            }
            Outcome::Surface(SurfaceOutcome::Captured(b)) => {
                self.number(6);
                self.text(b)
            }
            Outcome::Surface(SurfaceOutcome::Restored) => self.number(7),
            Outcome::Closed {
                code,
                reason,
                was_clean,
            } => {
                self.number(11);
                self.number((*code).into());
                self.text(reason);
                self.number((*was_clean).into())
            }
            Outcome::Message(m) => {
                self.number(if m.binary.is_some() { 12 } else { 8 });
                self.text(&m.event);
                self.text(&m.id);
                self.text(m.binary.as_deref().unwrap_or(m.data.as_bytes()));
                self.number(m.coalesced.into());
                self.text(m.protocol.as_bytes());
            }
            Outcome::Failed { kind, message } => {
                self.number(match kind {
                    FailureKind::Network => 1,
                    FailureKind::Refused => 2,
                    FailureKind::Unsupported => 3,
                    FailureKind::Aborted => 4,
                    FailureKind::Timeout => 9,
                    FailureKind::NotFound => 10,
                });
                self.text(message)
            }
            Outcome::Messages(_) => {
                self.number(3);
                self.text("a source parses a stream's messages one at a time")
            }
        }
    }
    pub fn answer(&mut self, a: &Result<Answer, DataError>) {
        let r = match a {
            Ok(Answer::Now(v)) => {
                self.number(0);
                return self.value(v);
            }
            Err(DataError::UnknownSource(s)) => {
                self.number(2);
                return self.text(s);
            }
            Err(DataError::BadArguments(s)) => {
                self.number(3);
                return self.text(s);
            }
            Err(DataError::Unavailable(s)) => {
                self.number(4);
                return self.text(s);
            }
            Ok(Answer::Later(r)) => r,
            _ => unreachable!(),
        };
        if let Some(x) = &r.storage {
            self.number(5);
            self.text(x);
            return self.optional(r.grants.as_deref());
        }
        if let Some(s) = r.surface.as_deref() {
            match s {
                SurfaceRequest::Capture { name } => {
                    self.number(7);
                    self.text(name)
                }
                SurfaceRequest::Restore { name, bytes } => {
                    self.number(8);
                    self.text(name);
                    self.text(bytes)
                }
                SurfaceRequest::Canvas {
                    name,
                    path,
                    encoding,
                    ..
                } => {
                    let extended = *encoding != Default::default();
                    self.number(if extended { 17 } else { 16 });
                    self.text(name);
                    self.text(path);
                    if extended {
                        self.text(&encoding.media_type);
                        self.number(encoding.quality.is_some().into());
                        self.number(encoding.quality.unwrap_or_default().to_bits());
                    }
                }
            }
            return self.optional(r.grants.as_deref());
        }
        self.number(1);
        self.number(r.held.into());
        self.number(r.prefetch.into());
        self.optional(r.preload.as_deref());
        self.number(match r.cache {
            CacheMode::Unspecified => 0,
            CacheMode::Default => 1,
            CacheMode::NoStore => 2,
            CacheMode::Reload => 3,
            CacheMode::NoCache => 4,
            CacheMode::ForceCache => 5,
            CacheMode::OnlyIfCached => 6,
        });
        self.number(match r.http {
            HttpScheduling::Ordered => 0,
            HttpScheduling::Independent { max_response_bytes } => max_response_bytes.into(),
        });
        self.number(r.stream.into());
        self.number(r.socket.into());
        self.optional(r.grants.as_deref());
        self.text(&r.method);
        self.text(&r.url);
        self.pairs(&r.headers);
        self.text(&r.body);
        if r.stream {
            self.number(r.protocols.len() as u64);
            for p in &r.protocols {
                self.text(p)
            }
        }
        self.number(r.long_poll.is_some().into());
        if let Some(p) = &r.long_poll {
            self.text(&p.cursor);
            self.text(&p.from);
            self.number(p.same_cursor_event.into())
        }
    }
}
impl Expected {
    pub fn request(t: Option<Target>, s: &Store, n: &str, v: &[Value], o: Option<&Outcome>) {
        let mut a = Self::default();
        a.number(match (t, o) {
            (None, None) => 3,
            (None, Some(_)) => 4,
            (Some(_), None) => 6,
            (Some(_), Some(_)) => 7,
        });
        a.text(n);
        a.value(&Value::list(v.to_vec()));
        match t {
            None => a.number(0),
            Some(Target::Resource(i)) => {
                a.number(1);
                a.number(i as u64)
            }
            Some(Target::Mutation(i)) => {
                a.number(2);
                a.number(i as u64)
            }
            Some(Target::Sent(i, j)) => {
                a.number(3);
                a.number(i as u64);
                a.number(j)
            }
        }
        a.number(s.granted().len() as u64);
        for name in s.granted() {
            a.text(name)
        }
        let snap = s.call_snapshot(s.granted());
        a.number(snap.len() as u64);
        for (k, v) in snap {
            a.text(k);
            a.text(v)
        }
        if let Some(o) = o {
            a.outcome(o)
        }
        match s.socket_call() {
            SocketCall::None => a.number(0),
            SocketCall::Mutation => a.number(1),
            SocketCall::Mapper(m) => {
                a.number(2);
                a.number(m.resource() as u64);
                a.number(m.ticket())
            }
        }
        a.number(s.socket_open().len() as u64);
        for (k, v) in s.socket_open() {
            a.number(*k as u64);
            a.number(*v);
            a.number(
                s.socket_buffered()
                    .iter()
                    .find(|p| p.0 == *k)
                    .map_or(0, |p| p.1),
            )
        }
        a.record(0)
    }
    pub fn draw(r: &exact_data_seam::DrawRequest<'_>) {
        let mut a = Self::default();
        for x in [r.canvas, 0, r.generation.into(), r.seq] {
            a.number(x)
        }
        a.text(r.surface);
        a.value(&Value::list(r.args.to_vec()));
        a.number(r.names.len() as u64);
        for name in r.names {
            a.text(name)
        }
        let f = &r.frame;
        for x in [
            f.time.to_bits(),
            f.mounted.to_bits(),
            f.cause.0.into(),
            f.width.to_bits(),
            f.height.to_bits(),
            f.pixel_width.into(),
            f.pixel_height.into(),
            f.scale.to_bits(),
        ] {
            a.number(x)
        }
        a.number(r.current_color.is_some().into());
        if let Some(c) = r.current_color {
            for x in [c.r.into(), c.g.into(), c.b.into(), c.a.to_bits()] {
                a.number(x)
            }
        }
        a.number(r.rtl.into());
        a.number(r.p3.into());
        a.record(1)
    }
}
