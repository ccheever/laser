use crate::{kernel::*, sanitize, ClipboardTempTracker, MAX_CLIPBOARD_BYTES};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde_json::{json, Value as Json};
use std::{
    collections::BTreeMap,
    fs::OpenOptions,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, PartialEq)]
pub enum HostReply {
    Done(Json),
    Pending { request_id: u64 },
}

/// Thin host pasteboard edge injected into `ClipboardNativeHost`.
pub trait ClipboardEdge: Send {
    fn read_text(&self) -> Option<String>;
    fn write_text(&mut self, text: &str) -> Result<(), String>;
    fn write_html(&mut self, clean_html: &str) -> Result<(), String>;
    fn write_png_spill(&mut self, clean_png: &[u8], expires_at_ms: u64) -> Result<PathBuf, String>;
    /// Called with the staged image once the door accepts the write.
    fn spill_accepted(&mut self, _path: &Path) {}
    /// Unlinks a spill this edge wrote and stops tracking it.
    fn discard_spill(&mut self, path: &Path);
    fn sweep_expired_spills(&mut self, now_ms: u64) -> usize;
    fn destroy(&mut self) -> usize;
    fn is_destroyed(&self) -> bool;
}
pub(crate) enum Op {
    ReadText,
    WriteText(String),
    WriteHtml(String),
    WritePng { png: Vec<u8>, expires_at_ms: u64 },
}

pub struct RealClipboardEdge {
    state: [u64; 5],
    text: String,
    html: String,
    dir: PathBuf,
    tag: String,
    tracker: ClipboardTempTracker,
    #[cfg(test)]
    pub(crate) seed_overwrite_spills: bool,
}
impl RealClipboardEdge {
    pub fn new(dir: PathBuf) -> Self {
        use std::hash::{BuildHasher, Hasher};
        let mut random = std::collections::hash_map::RandomState::new().build_hasher();
        let pid = std::process::id();
        random.write_u32(pid);
        let mut tag = [0u8; 40];
        let n = clip_session(pid.into(), random.finish(), &mut tag).unwrap();
        Self::with_session_tag(dir, String::from_utf8(tag[..n as usize].into()).unwrap())
    }
    pub(crate) fn with_session_tag(dir: PathBuf, tag: String) -> Self {
        Self {
            state: [0; 5],
            text: String::new(),
            html: String::new(),
            dir,
            tag,
            tracker: Default::default(),
            #[cfg(test)]
            seed_overwrite_spills: false,
        }
    }
    pub fn spill_dir(&self) -> &Path {
        &self.dir
    }
    pub fn last_html(&self) -> Option<&str> {
        clip_visible(self.state[1], true)
            .unwrap()
            .then_some(self.html.as_str())
    }
    pub fn spill_paths(&self) -> Vec<PathBuf> {
        self.tracker.paths()
    }
    fn apply(&mut self, event: u32, s: &str) -> Result<(), String> {
        let item = match clip_edge(&mut self.state, event).unwrap() {
            0 => return Err(message(10, 0, "")),
            2 => (s.to_owned(), String::new()),
            3 => (sanitize::plain_text(s), s.to_owned()),
            4 | 5 => (String::new(), String::new()),
            _ => unreachable!(),
        };
        (self.text, self.html) = item;
        Ok(())
    }
}
impl ClipboardEdge for RealClipboardEdge {
    fn read_text(&self) -> Option<String> {
        clip_visible(self.state[1], false)
            .unwrap()
            .then(|| self.text.clone())
    }
    fn write_text(&mut self, text: &str) -> Result<(), String> {
        self.apply(2, text)
    }
    fn write_html(&mut self, html: &str) -> Result<(), String> {
        self.apply(3, html)
    }
    fn write_png_spill(&mut self, data: &[u8], expiry: u64) -> Result<PathBuf, String> {
        let mut path = PathBuf::new();
        let mut file = None::<std::fs::File>;
        let mut completion = 0;
        let mut error = String::new();
        loop {
            let request = clip_spill(&mut self.state, completion).unwrap();
            let io = match request {
                0 => return Ok(path),
                1 => std::fs::create_dir_all(&self.dir),
                2 => {
                    let mut name = vec![0; self.tag.len() + 64];
                    let n = clip_filename(self.tag.as_bytes(), self.state[2], &mut name).unwrap();
                    path = self
                        .dir
                        .join(std::str::from_utf8(&name[..n as usize]).unwrap());
                    let mut options = OpenOptions::new();
                    options.write(true).create_new(true);
                    #[cfg(test)]
                    if self.seed_overwrite_spills {
                        options.create_new(false).create(true).truncate(true);
                    }
                    options.open(&path).map(|f| file = Some(f))
                }
                3 => file.as_mut().unwrap().write_all(data),
                4 => file.as_ref().unwrap().sync_all(),
                5 | 8 => {
                    drop(file.take());
                    Ok(())
                }
                6 => {
                    self.tracker.track(path.clone(), expiry);
                    Ok(())
                }
                7 => {
                    let _ = std::fs::remove_file(&path);
                    Ok(())
                }
                10..=14 => return Err(message(request, 0, &error)),
                _ => unreachable!(),
            };
            completion = match io {
                Ok(()) => 0,
                Err(e) => {
                    error = e.to_string();
                    if e.kind() == ErrorKind::AlreadyExists {
                        1
                    } else {
                        2
                    }
                }
            };
        }
    }
    fn spill_accepted(&mut self, _: &Path) {
        self.apply(4, "").unwrap()
    }
    fn discard_spill(&mut self, path: &Path) {
        self.tracker.discard(path);
    }
    fn sweep_expired_spills(&mut self, now: u64) -> usize {
        self.tracker.sweep_expired(now)
    }
    fn destroy(&mut self) -> usize {
        self.apply(5, "").unwrap();
        self.tracker.destroy()
    }
    fn is_destroyed(&self) -> bool {
        clip_edge(&mut self.state.clone(), 6).unwrap() != 0
    }
}
type Reply = Result<Json, DoorError>;
type Wake = (u64, LeaseId);
type Answer = (u64, Reply);
impl Op {
    fn tag(&self) -> u32 {
        match self {
            Self::ReadText => 1,
            Self::WriteText(_) => 2,
            Self::WriteHtml(_) => 3,
            Self::WritePng { .. } => 4,
        }
    }
    pub(crate) fn args(&self) -> BTreeMap<String, Json> {
        match (clip_arg(self.tag()).unwrap(), self) {
            (2, Self::WriteText(v)) => [("text".into(), json!(v))].into(),
            (3, Self::WriteHtml(v)) => [("html".into(), json!(v))].into(),
            (0, _) => BTreeMap::new(),
            _ => unreachable!(),
        }
    }
}
// K owns the descriptor and the request table. The host moves the
// original backing into the chosen slot without copying an owned PNG.
struct Packet {
    words: [u64; 3],
    bytes: Vec<u8>,
}
impl From<Op> for Packet {
    fn from(op: Op) -> Self {
        let kind = op.tag();
        let (bytes, expiry) = match op {
            Op::ReadText => (vec![], 0),
            Op::WriteText(s) | Op::WriteHtml(s) => (s.into_bytes(), 0),
            Op::WritePng { png, expires_at_ms } => (png, expires_at_ms),
        };
        let mut words = [0; 3];
        assert!(clip_packet(kind, bytes.len() as u64, expiry, &mut words).unwrap());
        Self { words, bytes }
    }
}
fn message(key: u32, x: u64, why: &str) -> String {
    let mut buf = vec![0; why.len() + 96];
    let n = clip_message(key, x, why.as_bytes(), &mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    String::from_utf8(buf).unwrap()
}

pub struct ClipboardNativeHost<E: ClipboardEdge = RealClipboardEdge> {
    edge: E,
    pub(crate) max_bytes: usize,
    ids: Vec<u64>,
    payloads: Vec<Option<Packet>>,
    counts: [u64; 2],
    resumed: Vec<Answer>,
    foreign: Vec<Wake>,
    #[cfg(test)]
    pub(crate) seed_keep_refused_spill: bool,
}
impl ClipboardNativeHost<RealClipboardEdge> {
    pub fn new_real(dir: PathBuf) -> Self {
        Self::new(RealClipboardEdge::new(dir))
    }
}
fn custom(code: &str, message: impl Into<String>) -> DoorError {
    DoorError::Custom {
        code: code.into(),
        message: message.into(),
    }
}
fn append(q: &mut Vec<u64>, wakes: Vec<Wake>) {
    for (id, lease) in wakes {
        while clip_wake(q, true, id, lease.0).unwrap() == 1 {
            q.resize(crate::grow(q.len()), 0)
        }
    }
}
impl<E: ClipboardEdge> ClipboardNativeHost<E> {
    pub fn new(edge: E) -> Self {
        Self {
            edge,
            max_bytes: MAX_CLIPBOARD_BYTES,
            ids: vec![],
            payloads: vec![],
            counts: [0; 2],
            resumed: vec![],
            foreign: vec![],
            #[cfg(test)]
            seed_keep_refused_spill: false,
        }
    }
    pub fn edge(&self) -> &E {
        &self.edge
    }
    #[cfg(test)]
    pub(crate) fn edge_mut(&mut self) -> &mut E {
        &mut self.edge
    }
    pub fn is_destroyed(&self) -> bool {
        self.edge.is_destroyed()
    }
    pub fn pending_count(&self) -> usize {
        clip_count(&self.ids).unwrap() as usize
    }
    fn retain_resumed(&mut self, replies: Vec<Answer>) {
        clip_transfer(&mut self.counts, false, replies.len() as u64, false).unwrap();
        self.resumed.extend(replies);
    }
    fn retain_wake(&mut self, wake: Wake) {
        clip_transfer(&mut self.counts, true, 1, false).unwrap();
        self.foreign.push(wake);
    }
    pub fn take_resumed(&mut self) -> Vec<Answer> {
        let n = clip_transfer(&mut self.counts, false, 0, true).unwrap();
        self.resumed.drain(..usize::try_from(n).unwrap()).collect()
    }
    pub fn take_unclaimed_wakes(&mut self) -> Vec<Wake> {
        let n = clip_transfer(&mut self.counts, true, 0, true).unwrap();
        self.foreign.drain(..usize::try_from(n).unwrap()).collect()
    }
    fn over(&self, tag: u32) -> DoorError {
        custom(
            &message(20, 0, ""),
            message(20 + tag, self.max_bytes as u64, ""),
        )
    }
    pub fn read_text(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        active: bool,
        fg: bool,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, active, fg, 1, 0, || Op::ReadText)
    }
    pub fn write_text(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        fg: bool,
        s: &str,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, false, fg, 2, s.len(), || {
            Op::WriteText(s.into())
        })
    }
    pub fn write_html(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        fg: bool,
        s: &str,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, false, fg, 3, s.len(), || {
            Op::WriteHtml(s.into())
        })
    }
    pub fn write_sanitized_png_spill<P: AsRef<[u8]> + Into<Vec<u8>>>(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        fg: bool,
        png: P,
        expires_at_ms: u64,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, false, fg, 4, png.as_ref().len(), || {
            Op::WritePng {
                png: png.into(),
                expires_at_ms,
            }
        })
    }
    fn call(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        active: bool,
        fg: bool,
        tag: u32,
        len: usize,
        load: impl FnOnce() -> Op,
    ) -> Result<HostReply, DoorError> {
        let origin = match clip_admit(tag, len as u64, self.max_bytes as u64, active).unwrap() {
            0 => return Err(self.over(tag)),
            1 => CallOrigin::App,
            2 => CallOrigin::UserGesture,
            _ => unreachable!(),
        };
        let op = load();
        let bytes = match &op {
            Op::WritePng { png, .. } => Some([("png", png.as_slice())]),
            _ => None,
        };
        let name = message(tag, 0, "");
        let mut package = [0; 64];
        let n = clip_identity(false, &mut package).unwrap() as usize;
        let (ctx, admission) = d.admit_call_with_bytes(
            c,
            std::str::from_utf8(&package[..n]).unwrap(),
            &name,
            &op.args(),
            bytes.as_ref().map_or(&[], |b| b),
            owner,
            origin,
            active,
            fg,
        )?;
        let id = ctx.request_id;
        let op = Packet::from(op);
        let kind = match admission {
            Admission::Acquired(_) => 0,
            Admission::Inherited(_) => 1,
            Admission::Queued(_) => 2,
        };
        match clip_host(4, tag, kind, 0, 0, false).unwrap() {
            15 => loop {
                let r = clip_queue(&mut self.ids, true, id, false, 0, 0, 0, 0).unwrap();
                match r >> 32 {
                    6 => {
                        self.ids.resize(crate::grow(self.ids.len()), 0);
                        self.payloads.resize_with(self.ids.len(), || None)
                    }
                    5 | 7 => {
                        self.payloads[usize::try_from(r & u64::from(u32::MAX)).unwrap()] = Some(op);
                        return Ok(HostReply::Pending { request_id: id });
                    }
                    _ => unreachable!(),
                }
            },
            16 => {
                let (result, more) = self.execute(d, c, id, op);
                let replies = self.resume(d, c, more);
                self.retain_resumed(replies);
                result.map(HostReply::Done)
            }
            _ => unreachable!(),
        }
    }
    pub fn resume(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        wakes: Vec<Wake>,
    ) -> Vec<Answer> {
        let mut q = vec![0; 2];
        append(&mut q, wakes);
        let mut answers = vec![];
        loop {
            let pos = clip_wake(&mut q, false, 0, 0).unwrap() as usize;
            if pos == 0 {
                return answers;
            }
            let (id, lease) = (q[pos], q[pos + 1]);
            let call = d.pending_call(id);
            let actual = call.and_then(|a| a.lease).map_or(0, |l| l.0);
            let generation = call.map_or(0, |a| a.context.generation);
            let r = clip_queue(
                &mut self.ids,
                false,
                id,
                call.is_some(),
                actual,
                lease,
                generation,
                d.generation,
            )
            .unwrap();
            let i = usize::try_from(r & u64::from(u32::MAX)).unwrap();
            let (reply, more) = match r >> 32 {
                0 => continue,
                1 => {
                    self.payloads[i] = None;
                    continue;
                }
                2 => {
                    self.retain_wake((id, LeaseId(lease)));
                    continue;
                }
                3 => {
                    self.payloads[i] = None;
                    (
                        Err(DoorError::Cancelled { request_id: id }),
                        d.cancel_call(c, id),
                    )
                }
                4 => {
                    let op = self.payloads[i].take().unwrap();
                    self.execute(d, c, id, op)
                }
                _ => unreachable!(),
            };
            append(&mut q, more);
            answers.push((id, reply))
        }
    }
    fn execute(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        id: u64,
        op: Packet,
    ) -> (Reply, Vec<Wake>) {
        let tag = u32::try_from(op.words[0]).unwrap();
        let raw = &op.bytes[..usize::try_from(op.words[1]).unwrap()];
        let mut staged = None;
        let mut html = String::new();
        let mut png = vec![];
        let mut value = Json::Null;
        let mut code = String::new();
        let mut request = clip_host(0, tag, 0, 0, 0, false).unwrap();
        let reply = loop {
            let effect = match request {
                0 => break Ok(value),
                1 => {
                    let text = self.edge.read_text();
                    let size = text.as_ref().map_or(0, String::len);
                    request =
                        clip_host(2, tag, 0, size as u64, self.max_bytes as u64, false).unwrap();
                    value = json!({"text":text});
                    continue;
                }
                2 => self.edge.write_text(std::str::from_utf8(raw).unwrap()),
                3 => {
                    let r = sanitize::sanitize_html(std::str::from_utf8(raw).unwrap())
                        .map(|s| html = s);
                    request = sanitized(tag, r, &mut code);
                    continue;
                }
                4 => {
                    let r = sanitize::sanitize_png(raw).map(|v| png = v);
                    request = sanitized(tag, r, &mut code);
                    continue;
                }
                5 => self.edge.write_html(&html).map(|()| value = json!(html)),
                6 => self
                    .edge
                    .write_png_spill(&png, op.words[2])
                    .map(|p| staged = Some(p)),
                9 => break Err(self.over(tag)),
                10 | 11 | 14 => break Err(custom(&message(request + 20, 0, ""), code)),
                12 | 13 => break Err(custom(&code, message(request + 20, 0, ""))),
                _ => unreachable!(),
            };
            request = clip_host(
                2,
                tag,
                effect.is_err() as u32,
                0,
                self.max_bytes as u64,
                false,
            )
            .unwrap();
            if let Err(e) = effect {
                code = e
            }
        };
        let wire = reply.clone().map_err(|e| match e {
            DoorError::Custom { code, .. } => code,
            _ => unreachable!(),
        });
        let (accepted, woken) = d.deliver_reply_waking(c, id, &wire);
        match clip_host(3, tag, accepted.is_err() as u32, 0, 0, staged.is_some()).unwrap() {
            7 => self.edge.spill_accepted(staged.as_ref().unwrap()),
            8 => {
                #[cfg(test)]
                if self.seed_keep_refused_spill {
                    return (accepted.and(reply), woken);
                }
                self.edge.discard_spill(staged.as_ref().unwrap())
            }
            0 => (),
            _ => unreachable!(),
        }
        (accepted.and(reply), woken)
    }
    pub fn sweep_expired_spills(&mut self, now: u64) -> usize {
        self.edge.sweep_expired_spills(now)
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) -> usize {
        let mut n = 0;
        let mut step = 0;
        loop {
            step = clip_destroy(step).unwrap();
            match step {
                1 => {
                    self.ids.clear();
                    self.payloads.clear()
                }
                2 => {
                    drop(self.take_resumed());
                }
                3 => {
                    drop(self.take_unclaimed_wakes());
                }
                4 => n = self.edge.destroy(),
                5 => {
                    d.destroy(c);
                }
                0 => return n,
                _ => unreachable!(),
            }
        }
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<(Json, Json), DoorError> {
        let mut step = 0;
        let mut results = [Json::Null, Json::Null];
        loop {
            let mut bytes = [0; 128];
            let request = clip_scenario(step, &mut bytes).unwrap();
            let s = std::str::from_utf8(&bytes).unwrap().trim_end_matches('\0');
            let answer = match request {
                1 => self.read_text(d, c, 1, true, true),
                2 => self.write_text(d, c, 1, true, s),
                3 => self.write_html(d, c, 1, true, s),
                4 => {
                    self.destroy(d, c);
                    let [text, html] = results;
                    return Ok((text, html));
                }
                _ => unreachable!(),
            }?;
            match (
                clip_scenario_result(step, matches!(answer, HostReply::Pending { .. })).unwrap(),
                answer,
            ) {
                (0, _) => (),
                (slot @ 1..=2, HostReply::Done(v)) => results[(slot - 1) as usize] = v,
                (3, HostReply::Pending { request_id }) => {
                    return Err(custom(&message(35, 0, ""), message(36, request_id, "")))
                }
                _ => unreachable!(),
            }
            step += 1;
        }
    }
}
fn sanitized(tag: u32, r: Result<(), sanitize::SanitizeError>, code: &mut String) -> u32 {
    let status = match r {
        Ok(()) => 0,
        Err(e) => {
            *code = e.code().into();
            crate::ffi::ExactClipboardStatus::of(&e) as u32
        }
    };
    clip_host(1, tag, status, 0, 0, false).unwrap()
}
