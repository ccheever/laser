// Foreign layouts end here. Each variable-length field borrows a span of b.
use super::*;
use exact_data_seam::{DrawRequest, Drawn};
#[derive(Default)]
pub(super) struct Fields {
    pub oversized: bool,
    pub f: Vec<u64>,
    pub b: Vec<u8>,
}
impl Fields {
    pub fn word(&mut self, n: u64) {
        self.f.push(n)
    }
    pub fn flag(&mut self, v: bool) {
        self.word(v.into())
    }
    pub fn bytes(&mut self, b: impl AsRef<[u8]>) {
        let s = b.as_ref();
        let Some(end) = self
            .b
            .len()
            .checked_add(s.len())
            .and_then(|n| u32::try_from(n).ok())
        else {
            self.oversized = true;
            return;
        };
        let start = u32::try_from(self.b.len()).unwrap();
        self.word(u64::from(end - start) << 32 | u64::from(start));
        self.b.extend_from_slice(s);
    }
    pub fn optional(&mut self, s: Option<impl AsRef<[u8]>>) {
        match s {
            Some(x) => self.bytes(x),
            None => self.word(u64::MAX),
        }
    }
    pub fn strings(&mut self, s: &[String]) {
        self.word(s.len() as u64);
        for x in s {
            self.bytes(x)
        }
    }
    pub fn value(&mut self, x: &Value) {
        self.bytes(x.to_bytes())
    }
    pub fn list(&mut self, args: &[Value]) {
        self.value(&Value::list(args.to_vec()))
    }
    pub fn pairs(&mut self, v: &[(String, String)]) {
        self.word(v.len() as u64);
        for (k, x) in v {
            self.bytes(k);
            self.bytes(x)
        }
    }
    pub fn keys(store: &Store) -> Self {
        let mut f = Self::default();
        f.strings(store.granted());
        for &(i, t) in store.socket_open() {
            f.word(i as u64);
            f.word(t)
        }
        f
    }
    pub fn call(
        target: Option<Target>,
        store: &Store,
        source: &str,
        args: &[Value],
        outcome: Option<&Outcome>,
    ) -> Self {
        let mut a = Self::default();
        a.flag(outcome.is_some());
        a.bytes(source);
        a.list(args);
        match target {
            None => a.word(0),
            Some(Target::Resource(i)) => a.f.extend([1, i as u64]),
            Some(Target::Mutation(i)) => a.f.extend([2, i as u64]),
            Some(Target::Sent(i, n)) => a.f.extend([3, i as u64, n]),
        }
        a.strings(store.granted());
        let snapshot = store.snapshot();
        a.word(snapshot.len() as u64);
        for (name, data) in snapshot {
            a.bytes(name);
            a.bytes(data)
        }
        if let Some(o) = outcome {
            a.outcome(o)
        }
        match store.socket_call() {
            SocketCall::None => a.word(0),
            SocketCall::Mutation => a.word(1),
            SocketCall::Mapper(s) => a.f.extend([2, s.resource() as u64, s.ticket()]),
        }
        for rows in [store.socket_buffered(), store.socket_open()] {
            a.word(rows.len() as u64);
            for &(i, n) in rows {
                a.f.extend([i as u64, n])
            }
        }
        a
    }
    pub fn outcome(&mut self, o: &Outcome) {
        match o {
            Outcome::Response(x) => {
                self.word(0);
                self.word(x.status.into());
                self.pairs(&x.headers);
                self.bytes(&x.body)
            }
            Outcome::Failed { kind, message } => {
                self.word(1);
                self.word(match kind {
                    FailureKind::Network => 0,
                    FailureKind::Refused => 1,
                    FailureKind::Unsupported => 2,
                    FailureKind::Aborted => 3,
                    FailureKind::Timeout => 4,
                    FailureKind::NotFound => 5,
                });
                self.bytes(message);
            }
            Outcome::Storage(b) => {
                self.word(2);
                self.bytes(b)
            }
            Outcome::Surface(SurfaceOutcome::Captured(b)) => {
                self.word(3);
                self.bytes(b)
            }
            Outcome::Surface(SurfaceOutcome::Restored) => self.word(4),
            Outcome::Message(m) => {
                self.word(5);
                self.flag(m.binary.is_some());
                self.bytes(&m.event);
                self.bytes(&m.id);
                self.bytes(m.binary.as_deref().unwrap_or(m.data.as_bytes()));
                self.word(m.coalesced.into());
                self.bytes(m.protocol.as_bytes());
            }
            Outcome::Messages(_) => self.word(6),
            Outcome::Closed {
                code,
                reason,
                was_clean,
            } => {
                self.word(7);
                self.word((*code).into());
                self.bytes(reason);
                self.flag(*was_clean)
            }
        }
    }
    pub fn answer(&mut self, result: &Result<Answer, DataError>) {
        let r = match result {
            Ok(Answer::Now(v)) => {
                self.word(0);
                return self.value(v);
            }
            Ok(Answer::Later(r)) => r,
            Err(e) => {
                let (kind, s) = match e {
                    DataError::UnknownSource(s) => (2, s),
                    DataError::BadArguments(s) => (3, s),
                    DataError::Unavailable(s) => (4, s),
                    DataError::Interface(s) => (5, s),
                    DataError::DeferredAtBake { message: s, .. } => (6, s),
                    DataError::Overrun(s) => (7, s),
                    DataError::Failed(_, s, _) => (8, s),
                };
                self.word(kind);
                return self.bytes(s);
            }
        };
        self.word(1);
        self.word(match r.http {
            HttpScheduling::Ordered => u64::MAX,
            HttpScheduling::Independent { max_response_bytes } => max_response_bytes.into(),
        });
        self.flag(r.continuation.is_some());
        self.optional(r.storage.as_ref());
        let (kind, name, payload, media, quality): (_, &str, &[u8], &str, Option<f64>) =
            match r.surface.as_deref() {
                None => (0, "", &[], "", None),
                Some(SurfaceRequest::Capture { name }) => (1, name, &[], "", None),
                Some(SurfaceRequest::Restore { name, bytes }) => (2, name, bytes, "", None),
                Some(SurfaceRequest::Canvas {
                    name,
                    path,
                    encoding,
                    ..
                }) => (
                    3,
                    name,
                    path.as_bytes(),
                    &encoding.media_type,
                    encoding.quality,
                ),
            };
        self.word(kind);
        self.bytes(name);
        self.bytes(payload);
        self.bytes(media);
        self.flag(quality.is_some());
        self.word(quality.unwrap_or_default().to_bits());
        self.optional(r.grants.as_ref());
        self.bytes(&r.method);
        self.bytes(&r.url);
        self.bytes(&r.body);
        for v in [r.stream, r.socket, r.bytes, r.upload_progress] {
            self.flag(v)
        }
        self.optional(r.long_poll.as_ref().map(|p| &p.cursor));
        self.optional(r.long_poll.as_ref().map(|p| &p.from));
        self.flag(r.long_poll.as_ref().is_some_and(|p| p.same_cursor_event));
        for v in [
            r.timeout_ms.is_some(),
            r.idle_timeout_ms.is_some(),
            r.body_from.is_some(),
            r.body_to.is_some(),
            r.redirect != Redirect::Follow,
        ] {
            self.flag(v)
        }
        self.optional((r.cache != CacheMode::Unspecified).then(|| r.cache.name()));
        self.optional(r.preload.as_deref());
        self.flag(r.prefetch);
        self.flag(r.held);
        self.flag(r.listen.is_some());
        self.pairs(&r.headers);
        self.strings(&r.protocols);
    }
    pub fn effects(store: &mut Store, result: &Result<Answer, DataError>) -> Self {
        let mut a = Self::default();
        let locked = store
            .take_locked_read()
            .map(|name| DataError::from(exact_data_seam::StoreError::Locked(name)).to_string());
        a.word(store.reads() as u64);
        a.word(store.entropy_draws() as u64);
        a.strings(&store.take_topics());
        let writes = store.take_writes();
        a.word(writes.len() as u64);
        for w in writes {
            a.bytes(w.name);
            a.optional(w.value);
            a.flag(w.durable)
        }
        let ops = store.take_sockets();
        a.word(ops.len() as u64);
        for (i, op) in ops {
            a.word(i as u64);
            let (kind, code, bytes) = match op {
                SocketOp::Text(s) => (0, 0, s.into_bytes()),
                SocketOp::Binary(b) => (1, 0, b),
                SocketOp::Close { code, reason } => (2, code, reason.into_bytes()),
                _ => (3, 0, vec![]),
            };
            a.word(kind);
            a.word(code.into());
            a.bytes(bytes)
        }
        a.optional(store.socket_overload());
        a.optional(locked);
        a.answer(result);
        a
    }
    pub fn overlay(source: &str, args: &[Value], answer: &Value, writes: &[Write<'_>]) -> Self {
        let mut a = Self::default();
        a.bytes(source);
        a.list(args);
        a.value(answer);
        a.word(writes.len() as u64);
        for w in writes {
            a.word(w.id);
            a.bytes(w.mutation);
            a.bytes(w.source);
            a.list(w.args);
            a.optional(w.reply.map(Value::to_bytes));
            a.flag(w.answered)
        }
        a
    }
    pub fn overlaid(result: Result<Option<Overlaid>, DataError>) -> Self {
        let mut a = Self::default();
        match result {
            Ok(None) => a.word(0),
            Ok(Some(o)) => {
                a.word(1);
                a.value(&o.value);
                a.word(o.keep.len() as u64);
                a.f.extend(o.keep)
            }
            Err(DataError::UnknownSource(s)) => {
                a.word(3);
                a.bytes(s)
            }
            Err(e) => {
                a.word(2);
                a.bytes(format!("{e:?}"))
            }
        }
        a
    }
    pub fn draw(r: &DrawRequest<'_>) -> Self {
        let mut a = Self::default();
        a.f.extend([r.canvas, r.generation.into(), r.seq]);
        a.bytes(r.surface);
        a.list(r.args);
        a.strings(r.names);
        let f = &r.frame;
        a.f.extend([
            f.time.to_bits(),
            f.mounted.to_bits(),
            f.cause.0.into(),
            f.width.to_bits(),
            f.height.to_bits(),
            f.pixel_width.into(),
            f.pixel_height.into(),
            f.scale.to_bits(),
        ]);
        a.flag(r.current_color.is_some());
        if let Some(c) = r.current_color {
            a.f.extend([c.r.into(), c.g.into(), c.b.into(), c.a.to_bits()])
        }
        a.flag(r.rtl);
        a.flag(r.p3);
        a
    }
    pub fn lists(d: Drawn) -> Self {
        let mut a = Self::default();
        a.flag(matches!(d, Drawn::Later));
        if let Drawn::Now(r) = d {
            a.word(r.lists.len() as u64);
            for b in r.lists {
                a.bytes(b)
            }
            a.flag(r.wants_frame);
            a.optional(r.error)
        }
        a
    }
}
