use super::*;

// No wire cursor in Rust. Only K-produced descriptors are projected.
pub(super) struct View<'a> {
    pub data: &'a [u8],
    pub words: std::vec::IntoIter<u64>,
}
impl<'a> View<'a> {
    pub fn word(&mut self) -> u64 {
        self.words.next().expect("K field")
    }
    pub fn flag(&mut self) -> bool {
        self.word() != 0
    }
    pub fn span(&self, s: u64) -> &'a [u8] {
        let at = (s & u64::from(u32::MAX)) as usize;
        &self.data[at..at + (s >> 32) as usize]
    }
    pub fn bytes(&mut self) -> &'a [u8] {
        let s = self.word();
        self.span(s)
    }
    pub fn text(&mut self) -> &'a str {
        std::str::from_utf8(self.bytes()).unwrap()
    }
    pub fn string(&mut self) -> String {
        self.text().into()
    }
    pub fn optional(&mut self) -> Option<String> {
        let s = self.word();
        (s != u64::MAX).then(|| String::from_utf8(self.span(s).to_vec()).unwrap())
    }
    pub fn value(&mut self) -> Value {
        Value::from_bytes(self.bytes()).unwrap()
    }
    pub fn args(&mut self) -> Value {
        self.value()
    }
    pub fn strings(&mut self) -> Vec<String> {
        (0..self.word()).map(|_| self.string()).collect()
    }
    pub fn pairs(&mut self) -> Vec<(String, String)> {
        (0..self.word())
            .map(|_| (self.string(), self.string()))
            .collect()
    }
    pub fn outcome(&mut self) -> Outcome {
        let kind = self.word();
        match kind {
            0 => Outcome::Response(Response {
                status: self.word() as u16,
                headers: self.pairs(),
                body: self.bytes().into(),
            }),
            5 => Outcome::Storage(self.bytes().into()),
            6 => Outcome::Surface(SurfaceOutcome::Captured(self.bytes().into())),
            7 => Outcome::Surface(SurfaceOutcome::Restored),
            8 | 12 => {
                let mut m = exact_data_seam::Message {
                    event: self.string(),
                    id: self.string(),
                    ..Default::default()
                };
                if kind == 8 {
                    m.data = self.string()
                } else {
                    m.binary = Some(self.bytes().into())
                }
                m.coalesced = self.word() as u32;
                m.protocol = self.string().into();
                Outcome::Message(m)
            }
            11 => Outcome::Closed {
                code: self.word() as u16,
                reason: self.string(),
                was_clean: self.flag(),
            },
            _ => Outcome::Failed {
                kind: match kind {
                    1 => FailureKind::Network,
                    2 => FailureKind::Refused,
                    3 => FailureKind::Unsupported,
                    4 => FailureKind::Aborted,
                    9 => FailureKind::Timeout,
                    10 => FailureKind::NotFound,
                    _ => unreachable!(),
                },
                message: self.string(),
            },
        }
    }
    pub fn answer(&mut self) -> Result<Answer, DataError> {
        let kind = self.word();
        let mut r = match kind {
            0 => return Ok(Answer::Now(self.value())),
            1 => {
                let mut r = Request::get("");
                r.held = self.flag();
                r.prefetch = self.flag();
                r.preload = self.optional().map(String::into_boxed_str);
                r.cache = [
                    CacheMode::Unspecified,
                    CacheMode::Default,
                    CacheMode::NoStore,
                    CacheMode::Reload,
                    CacheMode::NoCache,
                    CacheMode::ForceCache,
                    CacheMode::OnlyIfCached,
                ][self.word() as usize];
                let limit = self.word() as u32;
                if limit != 0 {
                    r.http = HttpScheduling::Independent {
                        max_response_bytes: limit,
                    }
                }
                r.stream = self.flag();
                r.socket = self.flag();
                r.grants = self.optional();
                r.method = self.string();
                r.url = self.string();
                r.headers = self.pairs();
                r.body = self.bytes().into();
                if r.stream {
                    r.protocols = self.strings()
                }
                if self.flag() {
                    r.long_poll = Some(Box::new(LongPoll {
                        cursor: self.string(),
                        from: self.string(),
                        same_cursor_event: self.flag(),
                    }))
                }
                return Ok(Answer::Later(r));
            }
            2 => return Err(DataError::UnknownSource(self.string())),
            3 => return Err(DataError::BadArguments(self.string())),
            4 => return Err(DataError::Unavailable(self.string())),
            5 => Request::storage(self.bytes().into()),
            7 => Request::capture_surface(self.string()),
            8 => Request::restore_surface(self.string(), self.bytes().into()),
            16 => Request::capture_canvas(self.string(), self.string()),
            17 => {
                let (name, path, media, present, q) = (
                    self.string(),
                    self.string(),
                    self.text(),
                    self.flag(),
                    self.word(),
                );
                Request::capture_canvas_as(name, path, media, present.then(|| f64::from_bits(q)))
            }
            _ => unreachable!(),
        };
        r.grants = self.optional();
        Ok(Answer::Later(r))
    }
    pub fn scope(&mut self) -> String {
        let n = usize::try_from(self.word()).expect("validated count");
        let names = &self.words.as_slice()[..n];
        let size = k::labi_grants(names, self.data, &mut []).unwrap();
        let mut dst = vec![0; size as usize];
        k::labi_grants(names, self.data, &mut dst).unwrap();
        for _ in 0..n {
            self.word();
        }
        String::from_utf8(dst).unwrap()
    }
    pub fn turn(&mut self, store: &mut Store) {
        store.set_socket_call(match self.word() {
            0 => SocketCall::None,
            1 => SocketCall::Mutation,
            2 => SocketCall::Mapper(Socket::new(self.word() as usize, self.word())),
            _ => unreachable!(),
        });
        let (open, buffered) = (0..self.word())
            .map(|_| {
                let i = self.word() as usize;
                ((i, self.word()), (i, self.word()))
            })
            .unzip();
        store.set_socket_open(open);
        store.set_socket_buffered(buffered);
    }
    pub fn effects(&mut self, store: &mut Store) -> Result<(), DataError> {
        if self.flag() {
            store.observe_external_read()
        }
        for _ in 0..self.word() {
            store.observe_topic(self.text())
        }
        for _ in 0..self.word() {
            store.observe_entropy()
        }
        for _ in 0..self.word() {
            let name = self.text();
            match self.word() {
                0 => store.forget(name)?,
                1 => store.set(name, self.text())?,
                2 => store.forget_durable(name)?,
                3 => store.set_durable(name, self.text())?,
                _ => unreachable!(),
            };
        }
        for _ in 0..self.word() {
            let socket = Socket::new(self.word() as usize, self.word());
            let op = match self.word() {
                0 => SocketOp::Text(self.string()),
                1 => SocketOp::Binary(self.bytes().into()),
                2 => SocketOp::Close {
                    code: self.word() as u16,
                    reason: self.string(),
                },
                _ => unreachable!(),
            };
            socket.send(store, op)?;
        }
        if let Some(why) = self.optional() {
            store.note_socket_overload(why)
        }
        Ok(())
    }
}

pub(super) fn message(code: u32) -> String {
    let mut dst = [0; 256];
    let len = k::labi_message(code, &mut dst).unwrap() as usize;
    String::from_utf8(dst[..len].to_vec()).unwrap()
}
fn diagnostic(code: u32, x: u64, y: u64, view: &mut View<'_>) -> String {
    use exact_plan::PlanError as P;
    match code {
        1 => error(P::Truncated {
            needed: x as usize,
            available: y as usize,
        }),
        10 => error(P::BadCount(x as u32)),
        11 => error(P::BadUtf8),
        16 => error(P::UnknownValueTag(x as u8)),
        17 => error(P::NonFiniteValue),
        18 => error(P::ValueTooDeep),
        31 | 32 | 37 | 48 => {
            let s = std::str::from_utf8(view.span(x)).unwrap();
            let prefix = message(code);
            match code {
                31 => format!("{prefix}{s:?}: expected a non-empty RFC 7230 token"),
                32 => format!("{prefix}{s:?}"),
                _ => prefix + s,
            }
        }
        54 => error(view.answer()),
        _ => message(code),
    }
}
pub(super) fn simple(op: u32, b: &[u8]) -> Result<Vec<u8>, String> {
    u32::try_from(b.len()).map_err(|_| message(20))?;
    let n = k::labi_simple(op, b, &mut []).map_err(error)?;
    if n == 0 {
        return Err(message(20));
    }
    let mut dst = vec![0; n as usize];
    k::labi_simple(op, b, &mut dst).map_err(error)?;
    Ok(dst)
}
pub(super) fn encode(mode: u32, fields: Fields) -> Result<Vec<u8>, String> {
    if fields.oversized {
        return Err(message(20));
    }
    let call = |dst: &mut [u8]| k::labi_encode(mode, &fields.f, &fields.b, dst).map_err(error);
    let status = call(&mut [])?;
    if status >> 32 != 0 {
        return Err(message((status >> 32) as u32));
    }
    let mut dst = vec![0; status as usize];
    assert_eq!(call(&mut dst)?, status);
    Ok(dst)
}
pub(super) fn decode<'a>(
    mode: u32,
    data: &'a [u8],
    keys: Fields,
    reader: Option<&mut Reader<'_>>,
) -> Result<View<'a>, String> {
    decode_with(mode, data, keys, reader, || {})
}
pub(super) fn request<'a>(input: &'a [u8], data: &impl DataSource) -> Result<View<'a>, String> {
    decode_with(0, input, Fields::default(), None, || {
        let _ = data.grants();
    })
}
fn decode_with<'a>(
    mode: u32,
    data: &'a [u8],
    keys: Fields,
    mut reader: Option<&mut Reader<'_>>,
    observe: impl Fn(),
) -> Result<View<'a>, String> {
    if keys.oversized || u32::try_from(data.len()).is_err() {
        return Err(message(20));
    }
    let mut fields = vec![0; 64];
    loop {
        let status = k::labi_decode(mode, data, &keys.f, &keys.b, &mut fields).map_err(error)?;
        let code = (status >> 32) as u32;
        if code == 99 {
            fields.resize(fields.len() * 2, 0);
            continue;
        }
        if status & 0x80000000 != 0 {
            observe()
        }
        fields.truncate((status & 0x7fffffff) as usize);
        let mut v = View {
            data,
            words: fields.into_iter(),
        };
        let (used, x, y) = (v.word(), v.word(), v.word());
        if let Some(r) = reader.take() {
            r.bytes(used as usize).unwrap();
        }
        if code == 82 {
            // The Plan dependency gets first refusal before the end check.
            v.word();
            Plan::decode(v.bytes()).map_err(error)?;
            return Err(message(55));
        }
        if code != 0 {
            return Err(diagnostic(code, x, y, &mut v));
        }
        return Ok(v);
    }
}
