use crate::kernel::*;
use crate::pieces;

use crate::{MediaKind, PhotosError, PhotosSession, PACKAGE_ID};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId, WaiterId};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum DoorCallOutcome {
    Settled(Json, Woken),
    Queued { request_id: u64, waiter: WaiterId },
}

pub type Woken = Vec<(u64, LeaseId)>;

pub const MAX_SCHEMA_SELECTION: usize = 64;

pub const DEFAULT_MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;

pub const ALLOWED_IMAGE_MIMES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/heic",
    "image/heif",
    "image/gif",
];

pub const ALLOWED_VIDEO_MIMES: &[&str] = &["video/mp4", "video/quicktime", "video/webm"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickPolicy {
    pub max_count: usize,
    pub max_bytes_per_item: u64,
    pub allow_images: bool,
    pub allow_videos: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickedAttachment {
    pub id: String,
    pub kind: MediaKind,
    pub mime_type: String,
    pub byte_len: u64,
    pub staged_path: PathBuf,
}

impl Default for PickPolicy {
    fn default() -> Self {
        let mut v = [0; 4];
        assert_eq!(ph_default(&mut v).unwrap(), 0);
        Self {
            max_count: v[0] as usize,
            max_bytes_per_item: v[1],
            allow_images: v[2] != 0,
            allow_videos: v[3] != 0,
        }
    }
}
fn mime(s: &str, bytes: u64, p: &PickPolicy) -> Result<(MediaKind, String), PhotosError> {
    if s.len() > pieces::PART {
        let mut span = [0; 2];
        let mut start = 0;
        for chunk in pieces::chunks(s) {
            assert!(ph_trim_part(chunk.as_bytes(), start, &mut span).unwrap());
            start += chunk.len() as u64;
        }
        let trimmed = &s[span[0] as usize..span[1] as usize];
        if trimmed.len() <= pieces::PART {
            return mime(trimmed, bytes, p);
        }
        // Every accepted format fits in one part. Ask K to render the
        // unsupported case, then fold each piece with Base's ASCII rule.
        let mut buf = [0; 100];
        let code = ph_mime(
            b"~",
            bytes,
            p.max_bytes_per_item,
            p.allow_images,
            p.allow_videos,
            &mut buf,
        )
        .unwrap();
        assert_eq!(code >> 32, 3);
        let mut result = Vec::new();
        for &c in &buf[..code as u32 as usize] {
            if c != b'~' {
                result.push(c);
                continue;
            }
            for chunk in pieces::chunks(trimmed) {
                let offset = result.len();
                result.extend_from_slice(chunk.as_bytes());
                base_ascii(&mut result[offset..], false).unwrap();
            }
        }
        return Err(PhotosError::UnsupportedMime(
            String::from_utf8(result).unwrap(),
        ));
    }
    let mut buf = vec![0; s.len() + 100];
    let v = ph_mime(
        s.as_bytes(),
        bytes,
        p.max_bytes_per_item,
        p.allow_images,
        p.allow_videos,
        &mut buf,
    )
    .unwrap();
    buf.truncate(usize::try_from(v & u64::from(u32::MAX)).unwrap());
    let text = String::from_utf8(buf).unwrap();
    match v >> 32 {
        1 => Ok((MediaKind::Image, text)),
        2 => Ok((MediaKind::Video, text)),
        3 => Err(PhotosError::UnsupportedMime(text)),
        4 => Err(PhotosError::FileTooLarge {
            bytes,
            limit: p.max_bytes_per_item,
        }),
        _ => unreachable!(),
    }
}
pub fn validate_mime_and_size(
    s: &str,
    bytes: u64,
    p: &PickPolicy,
) -> Result<MediaKind, PhotosError> {
    mime(s, bytes, p).map(|v| v.0)
}
fn message(tag: u32, s: &str) -> String {
    if s.len() > pieces::PART {
        let mut buf = [0; 160];
        let n = ph_message(tag, b"~", &mut buf).unwrap();
        return String::from_utf8(pieces::render(&buf[..n as usize], &[s], None)).unwrap();
    }
    let mut dst = vec![0; s.len() + 160];
    let n = ph_message(tag, s.as_bytes(), &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
type Reply = Result<Json, DoorError>;
pub struct NativePhotosHost {
    s: [u64; 6],
    dir: PathBuf,
    policy: PickPolicy,
    loads: PhotosSession,
    // Kept solely for the public borrowed slice and host paths.
    items: Vec<PickedAttachment>,
    rows: Vec<PhAsset>,
    ids: Vec<u8>,
    queue: Vec<u64>,
    answered: [u64; 1],
    unknown: Vec<String>,
    resumed: Vec<(u64, Reply)>,
}
impl NativePhotosHost {
    pub fn new(id: u64, generation: u64, root: impl AsRef<Path>, policy: PickPolicy) -> Self {
        let mut s = [id, generation, policy.max_count as u64, 0, 0, 0];
        let mut dst = [0; 80];
        let n = ph_stage(&mut s, 0, &[], &[], 0, &mut dst).unwrap();
        let dir = root
            .as_ref()
            .join(std::str::from_utf8(&dst[..n as usize]).unwrap());
        Self {
            s,
            dir,
            policy,
            loads: PhotosSession::default(),
            items: vec![],
            rows: vec![PhAsset::default(); s[2] as usize],
            ids: vec![0; 256 * s[2] as usize],
            queue: vec![0; 9],
            answered: [0],
            unknown: vec![],
            resumed: vec![],
        }
    }
    pub fn session_id(&self) -> u64 {
        self.s[0]
    }
    pub fn generation(&self) -> u64 {
        self.s[1]
    }
    pub fn is_destroyed(&self) -> bool {
        self.s[5] != 0
    }
    pub fn staging_dir(&self) -> &Path {
        &self.dir
    }
    pub fn staged_attachments(&self) -> &[PickedAttachment] {
        &self.items[..self.s[3] as usize]
    }
    pub fn stage_picked_bytes(
        &mut self,
        request: u64,
        id: &str,
        s: &str,
        bytes: &[u8],
        uri: Option<&str>,
    ) -> Result<PickedAttachment, PhotosError> {
        match ph_stage(&mut self.s, 1, pieces::bounded(id), &[], 0, &mut []).unwrap() {
            1 => return Err(PhotosError::Destroyed),
            2 => return Err(PhotosError::InvalidAssetId(message(5, id))),
            3 => {
                return Err(PhotosError::SelectionLimitExceeded {
                    count: self.s[3] as usize + 1,
                    limit: self.s[2] as usize,
                })
            }
            _ => {}
        }
        self.loads.begin_load(request, uri)?;
        let mut saved = None;
        let byte_len = bytes.len() as u64;
        let mut mime_type = String::new();
        let mut kind = MediaKind::Image;
        let mut staged_path = PathBuf::new();
        let mut event = 0;
        loop {
            event = ph_next(event, uri.is_some(), saved.is_some()).unwrap();
            let r = match event {
                1 => mime(s, byte_len, &self.policy).map(|(k, m)| {
                    kind = k;
                    mime_type = m;
                }),
                2 => match ph_stage(
                    &mut self.s,
                    2,
                    &[],
                    crate::uri_loan(uri.unwrap(), &mut [0; 128]),
                    kind as u32 + 1,
                    &mut [],
                )
                .unwrap()
                {
                    4 => Err(PhotosError::UnsupportedMime(message(0, ""))),
                    _ => Ok(()),
                },
                3 => fs::create_dir_all(&self.dir).map_err(|e| PhotosError::Io(e.to_string())),
                4 => {
                    let mut buf = [0; 300];
                    let n = ph_stage(&mut self.s, 3, id.as_bytes(), &[], 0, &mut buf).unwrap();
                    staged_path = self
                        .dir
                        .join(std::str::from_utf8(&buf[..n as usize]).unwrap());
                    fs::write(&staged_path, bytes).map_err(|e| PhotosError::Io(e.to_string()))
                }
                5 => {
                    self.loads.cancel_load(request);
                    continue;
                }
                6 => {
                    let item = PickedAttachment {
                        id: id.into(),
                        kind,
                        mime_type,
                        byte_len,
                        staged_path,
                    };
                    self.items.push(item.clone());
                    assert!(ph_publish(
                        &mut self.s,
                        &mut self.rows,
                        &mut self.ids,
                        id.as_bytes(),
                        kind as u32 + 1
                    )
                    .unwrap());
                    return Ok(item);
                }
                7 => return Err(saved.unwrap()),
                _ => unreachable!(),
            };
            saved = r.err();
        }
    }
    fn queued(&mut self, op: u32, id: u64, action: u64) -> u64 {
        loop {
            let n = ph_queue(&mut self.queue, op, id, action).unwrap();
            if n != u64::MAX {
                return n;
            }
            self.queue.resize(pieces::grow(self.queue.len(), 0), 0)
        }
    }
    pub fn call_through_door(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        operation: &str,
        args: BTreeMap<String, Json>,
        owner: u64,
        origin: CallOrigin,
        active: bool,
        fg: bool,
    ) -> Result<DoorCallOutcome, DoorError> {
        let action = ph_operation(self.is_destroyed(), pieces::bounded(operation)).unwrap();
        let mut f = [0; 3];
        let (mut result, mut id) = (0, 0);
        let (mut waiter, mut failure, mut answer) = (None, None, None);
        let mut wakes = vec![];
        loop {
            let cmd = ph_call(
                &mut f,
                &mut self.queue,
                action,
                id,
                self.unknown.len() as u64,
                result,
            )
            .unwrap();
            if cmd == 10 {
                self.queue.resize(pieces::grow(self.queue.len(), 0), 0);
                continue;
            }
            result = 0;
            match cmd {
                1 => match d.admit_call(
                    c,
                    PACKAGE_ID,
                    operation,
                    &args,
                    owner,
                    origin.clone(),
                    active,
                    fg,
                    false,
                    None,
                    None,
                ) {
                    Ok((ctx, a)) => {
                        id = ctx.request_id;
                        if let Admission::Queued(w) = a {
                            waiter = Some(w);
                            result = 1;
                        }
                    }
                    Err(e) => {
                        failure = Some(e);
                        result = 2;
                    }
                },
                2 => {
                    if f[2] > 3 {
                        self.unknown.push(operation.into());
                    }
                    return Ok(DoorCallOutcome::Queued {
                        request_id: f[1],
                        waiter: waiter.unwrap(),
                    });
                }
                3 => answer = Some(self.run(f[2], operation)),
                4 => match d.deliver_reply(c, f[1], &self.wire(answer.as_ref().unwrap())) {
                    Ok(w) => wakes = w,
                    Err(e) => {
                        failure = Some(e);
                        result = 2;
                    }
                },
                5 => wakes = self.drain_woken(d, c, wakes),
                6 => return answer.unwrap().map(|v| DoorCallOutcome::Settled(v, wakes)),
                8 => {
                    return Err(DoorError::SessionDestroyed {
                        session_id: self.session_id(),
                    })
                }
                9 => return Err(failure.unwrap()),
                _ => unreachable!(),
            }
        }
    }
    fn run(&self, action: u64, name: &str) -> Reply {
        if self.is_destroyed() {
            return Err(DoorError::SessionDestroyed {
                session_id: self.session_id(),
            });
        }
        match action {
            1 => {
                let mut dst = vec![0; 2 + 321 * self.rows.len()];
                let n = ph_settle(
                    &self.s,
                    &self.rows,
                    &self.ids,
                    &[],
                    &[],
                    true,
                    true,
                    &mut dst,
                )
                .unwrap();
                Ok(serde_json::from_slice(&dst[..n as usize]).unwrap())
            }
            2 => Err(DoorError::Custom {
                code: message(1, ""),
                message: message(2, ""),
            }),
            _ => Err(DoorError::Custom {
                code: message(3, ""),
                message: message(4, name),
            }),
        }
    }
    pub fn drain_woken(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        w: Woken,
    ) -> Woken {
        let mut other = vec![];
        let mut wakes = Grants(vec![0; 10]);
        wakes.extend(w);
        while let Some((id, lease)) = wakes.next() {
            let action = self.queued(2, id, 0);
            if action == 0 {
                if ph_forward(false, d.holds_grant(id, lease)).unwrap() {
                    other.push((id, lease))
                }
                continue;
            }
            let mut r = self.run(
                action,
                if action > 3 {
                    &self.unknown[action as usize - 4]
                } else {
                    ""
                },
            );
            match d.deliver_reply(c, id, &self.wire(&r)) {
                Ok(next) => wakes.extend(next),
                Err(e) => r = Err(e),
            }
            let slot = ph_result(&mut self.answered, false).unwrap();
            assert_eq!(slot, self.resumed.len() as u64);
            self.resumed.push((id, r));
        }
        other
    }
    pub fn take_resumed(&mut self) -> Vec<(u64, Reply)> {
        let count = ph_result(&mut self.answered, true).unwrap();
        self.resumed.drain(..count as usize).collect()
    }
    pub fn cancel_queued(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        id: u64,
    ) -> Option<Woken> {
        if self.queued(2, id, 0) == 0 {
            return None;
        }
        let w = d.cancel_call(c, id);
        Some(self.drain_woken(d, c, w))
    }
    pub fn destroy_through_door(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Woken {
        let mut w = vec![];
        self.cleanup(true, |id| w.extend(d.cancel_call(c, id)));
        w.retain(|&(id, lease)| ph_forward(false, d.holds_grant(id, lease)).unwrap());
        w
    }
    pub fn destroy(&mut self) {
        self.cleanup(false, |_| unreachable!());
    }
    fn cleanup(&mut self, through: bool, mut cancel: impl FnMut(u64)) {
        let mut frame = [0; 3];
        loop {
            match ph_cleanup(&mut frame, &mut self.queue, &mut self.s, through).unwrap() {
                1 => cancel(frame[1]),
                2 => self.loads.destroy(),
                3 => {
                    let _ = fs::remove_file(&self.items[frame[1] as usize].staged_path);
                }
                4 => {
                    self.items.clear();
                    let _ = fs::remove_dir_all(&self.dir);
                }
                5 => return,
                _ => unreachable!(),
            }
        }
    }
    fn wire(&self, r: &Reply) -> Result<Json, String> {
        r.clone().map_err(|e| {
            let (code, msg) = match &e {
                DoorError::Custom { code, message } => (code.as_bytes(), message.as_str()),
                DoorError::SessionDestroyed { .. } => (&[][..], ""),
                _ => unreachable!(),
            };
            pieces::render_parts(msg, |part, first, last, dst| {
                ph_settle(&self.s, &self.rows, &self.ids, code, part, first, last, dst).unwrap()
            })
        })
    }
}

// Rust lends the incoming grants. K owns the order and removal of each grant.
struct Grants(Vec<u64>);
impl Grants {
    fn extend(&mut self, w: Vec<(u64, LeaseId)>) {
        for (id, lease) in w {
            while ph_wakes(&mut self.0, true, id, lease.0).unwrap() == 1 {
                self.0.resize(pieces::grow(self.0.len(), 4), 0)
            }
        }
    }
    fn next(&mut self) -> Option<(u64, LeaseId)> {
        let i = ph_wakes(&mut self.0, false, 0, 0).unwrap() as usize;
        (i != 0).then(|| (self.0[i], LeaseId(self.0[i + 1])))
    }
}
