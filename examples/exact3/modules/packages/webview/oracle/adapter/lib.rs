mod k;
use k::*;
pub mod artifact_jail;

#[cfg(test)]
mod adapter_tests;
pub mod native;
#[cfg(test)]
mod tests;

use exact_module_door::SessionGrants;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const PACKAGE_ID: &str = "@exact/webview";

/// Implementation files of each native slice, relative to the package directory and
/// declared in the slice's `AdapterSources`. Both slices of a target share its profile
/// helpers, so a standalone build of either slice compiles them.
pub const ANDROID_EMBED_SOURCES: [&str; 2] = [
    "android/ExactWebView.kt",
    "android/ExactWebViewProfileHelpers.kt",
];
pub const ANDROID_PARTITIONED_SOURCES: [&str; 2] = [
    "android/ExactWebViewPartitioned.kt",
    "android/ExactWebViewProfileHelpers.kt",
];
pub const IOS_EMBED_SOURCES: [&str; 2] = [
    "swift/ExactWebView.swift",
    "swift/ExactWebViewProfileHelpers.swift",
];
pub const IOS_PARTITIONED_SOURCES: [&str; 2] = [
    "swift/ExactWebViewPartitioned.swift",
    "swift/ExactWebViewProfileHelpers.swift",
];

pub const GRANT_ATTACH: &str = "webview.partition.attach";
pub const GRANT_ADMIN: &str = "webview.partition.admin";

/// Declared refusal of the `partitioned` slice on Web (LLP 1209.003 D1 row 8,
/// LLP 1172.008.000 §3.1). The `embed` slice stays supported there.
pub const WEB_PARTITIONED_REFUSAL: &str = "Web sandboxed iframes expose no persistent storage partitions or partition administration (LLP 1209.003 D1).";

/// Stable persistent partition identity surviving relaunch (LLP 1172.008.000 §3.1).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PartitionKey {
    pub app_id: String,
    pub partition_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartitionKind {
    Persistent(PartitionKey),
    Ephemeral { session_id: u64, ephemeral_id: u64 },
}

/// Session- and generation-scoped live WebView handle (prevents multi-window ID collisions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WebViewHandle {
    pub session_id: u64,
    pub generation: u64,
    pub view_id: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DelegatedPermission {
    Camera,
    Microphone,
    Geolocation,
    ProtectedMediaId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IsolatedMessage {
    pub origin: String,
    pub channel: String,
    pub payload: Json,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebViewError {
    CrossAppPartitionRefused {
        caller_app: String,
        target_app: String,
    },
    GrantDenied(&'static str),
    EphemeralAdminRefused,
    InvalidIdentifier(String),
    UnknownHandle(WebViewHandle),
    MessageOriginRefused {
        expected: String,
        actual: String,
    },
    NavigationBlocked(String),
    DeclaredRefusal(String),
    Destroyed,
    Io(String),
}

fn check_capacity(size: usize) {
    assert!(
        wv_fits(u64::try_from(size).unwrap()).unwrap(),
        "WebView loan exceeds frame capacity"
    );
}
fn loan(size: usize) -> Vec<u8> {
    check_capacity(size);
    vec![0; size]
}
// Tag and length share a 64-bit return value. Decode the length field.
fn low_word(word: impl TryInto<u64>) -> u32 {
    let value = word.try_into().ok().expect("negative ABI result");
    u32::try_from(value & u64::from(u32::MAX)).unwrap()
}
fn frames<T: AsRef<str>>(items: impl IntoIterator<Item = T>) -> Vec<u8> {
    let mut bytes = vec![];
    for item in items {
        let text = item.as_ref();
        check_capacity(bytes.len() + 4 + text.len());
        bytes.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        bytes.extend(text.as_bytes());
    }
    bytes
}
fn frame<'a>(data: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    let v = &data[4..4 + n];
    *data = &data[4 + n..];
    v
}
fn strings(mut data: &[u8]) -> Vec<String> {
    let mut result = vec![];
    while !data.is_empty() {
        result.push(String::from_utf8(frame(&mut data).to_owned()).unwrap());
    }
    result
}
fn add_name(rows: &mut Vec<u8>, name: &str, unique: bool, lower: bool) {
    let mut buf = loan(rows.len() + 4 + name.len());
    let n = wv_names(rows, name.as_bytes(), unique, lower, &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    *rows = buf;
}

type ViewResult<T = ()> = Result<T, WebViewError>;
pub struct PartitionStore {
    root: PathBuf,
}
impl PartitionStore {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().into(),
        }
    }
    pub fn ensure_persistent_for_attach(
        &self,
        caller: &str,
        grants: &SessionGrants,
        key: &PartitionKey,
    ) -> ViewResult<PathBuf> {
        self.run(0, caller, grants, &key.app_id, &key.partition_id, false)
            .map(|r| r.0)
    }
    pub fn list_partitions(
        &self,
        caller: &str,
        grants: &SessionGrants,
        app: &str,
    ) -> ViewResult<Vec<String>> {
        self.run(1, caller, grants, app, "", false).map(|r| r.1)
    }
    pub fn clear_partition_data(
        &self,
        caller: &str,
        grants: &SessionGrants,
        partition: &PartitionKind,
    ) -> ViewResult {
        self.admin(2, caller, grants, partition)
    }
    pub fn delete_partition(
        &self,
        caller: &str,
        grants: &SessionGrants,
        partition: &PartitionKind,
    ) -> ViewResult {
        self.admin(3, caller, grants, partition)
    }
    fn admin(
        &self,
        op: u32,
        caller: &str,
        g: &SessionGrants,
        partition: &PartitionKind,
    ) -> ViewResult {
        let (app, id, eph) = match partition {
            PartitionKind::Persistent(k) => (k.app_id.as_str(), k.partition_id.as_str(), false),
            _ => ("", "", true),
        };
        self.run(op, caller, g, app, id, eph).map(|_| ())
    }
    fn run(
        &self,
        op: u32,
        caller: &str,
        g: &SessionGrants,
        app: &str,
        id: &str,
        eph: bool,
    ) -> ViewResult<(PathBuf, Vec<String>)> {
        use WebViewError::*;
        let mut rel = loan(app.len() + if op == 1 { 0 } else { 1 + id.len() });
        let mut request = wv_store(
            op,
            eph,
            caller.as_bytes(),
            app.as_bytes(),
            id.as_bytes(),
            &frames(&g.capabilities),
            &mut rel,
        )
        .unwrap();
        match request {
            1 => return Err(EphemeralAdminRefused),
            2 => {
                return Err(CrossAppPartitionRefused {
                    caller_app: caller.into(),
                    target_app: app.into(),
                })
            }
            3 => return Err(GrantDenied(GRANT_ATTACH)),
            4 => return Err(GrantDenied(GRANT_ADMIN)),
            5 | 6 => {
                let value = if request == 5 { app } else { id };
                let mut dst = loan(value.len() * 10 + 32);
                let n = wv_invalid(request == 5, value.as_bytes(), &mut dst).unwrap();
                assert_ne!(n, 0);
                dst.truncate(usize::try_from(n).unwrap());
                return Err(InvalidIdentifier(String::from_utf8(dst).unwrap()));
            }
            11 | 12 => (),
            _ => panic!("store ABI refusal {request}"),
        }
        let path = self.root.join(String::from_utf8(rel).unwrap());
        let mut names = vec![];
        let mut dir: Option<fs::ReadDir> = None;
        let mut entry: Option<fs::DirEntry> = None;
        let mut error = None;
        loop {
            let completion = match request {
                0 => return Ok((path, strings(&names))),
                8 => return Err(Io(error.take().unwrap())),
                11 => fs::create_dir_all(&path).map(|_| 1),
                12 => Ok(path.exists() as u32),
                13 => fs::read_dir(&path).map(|v| {
                    dir = Some(v);
                    1
                }),
                14 => dir.as_mut().unwrap().next().transpose().map(|v| {
                    entry = v;
                    entry.is_some() as u32
                }),
                15 => entry
                    .as_ref()
                    .unwrap()
                    .file_type()
                    .map(|t| 1 + t.is_dir() as u32),
                16 => fs::remove_dir_all(&path).map(|_| 1),
                17 => fs::remove_dir_all(entry.as_ref().unwrap().path()).map(|_| 1),
                18 => fs::remove_file(entry.as_ref().unwrap().path()).map(|_| 1),
                19 => {
                    if let Some(name) = entry.as_ref().unwrap().file_name().to_str() {
                        add_name(&mut names, name, false, false)
                    }
                    Ok(1)
                }
                _ => unreachable!(),
            };
            let code = completion.unwrap_or_else(|e| {
                error = Some(e.to_string());
                3
            });
            request = wv_io(op, request, code).unwrap();
        }
    }
}

pub fn schema() -> ModuleSchema {
    let mut buf = loan(8192);
    let n = wv_schema(&mut buf).unwrap();
    serde_json::from_slice(&buf[..n as usize]).unwrap()
}
#[derive(Clone, Default)]
pub struct WebViewReducer;
impl L1Reducer for WebViewReducer {
    fn initial_state(&self) -> ReducerState {
        let init = |durable| {
            let mut buf = [0; 32];
            let n = wv_initial(durable, &mut buf).unwrap();
            serde_json::from_slice(&buf[..n as usize]).unwrap()
        };
        ReducerState {
            session: init(false),
            durable: init(true),
        }
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        env: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let (call, id, op, args) = match input {
            ReducerInput::Call {
                request_id,
                operation,
                args,
            } => (
                true,
                *request_id,
                operation.as_bytes(),
                serde_json::to_vec(args).unwrap(),
            ),
            _ => (false, 0, &[][..], vec![]),
        };
        let data = serde_json::to_vec(&state.durable).unwrap();
        let mut dst = loan(data.len() * 18 + 256);
        let r = wv_reduce(call, env.target == Target::Web, op, &args, &data, &mut dst).unwrap();
        assert_ne!(r, -3, "cannot access partitions on a non-object");
        assert!(r >= 0);
        let mut next = state.clone();
        let value = &dst[..low_word(r) as usize];
        let result = match r >> 32 {
            0 => return (next, vec![]),
            1 => Ok(serde_json::from_slice(value).unwrap()),
            2 => {
                next.durable = serde_json::from_slice(value).unwrap();
                Ok(Json::Null)
            }
            3 => Err(String::from_utf8(value.into()).unwrap()),
            _ => unreachable!(),
        };
        (
            next,
            vec![ReducerEffect::Reply {
                request_id: id,
                result,
            }],
        )
    }
}

// The K image is authoritative. Rust only materializes values for the
// public borrowed return types. Drop those projections on publication.
struct Projection {
    partition: PartitionKind,
    messages: Vec<IsolatedMessage>,
}
pub struct WebViewSession {
    state: Vec<u8>,
    borrowed: std::sync::OnceLock<Vec<Projection>>,
}
fn text<'a>(data: &mut &'a [u8]) -> &'a str {
    std::str::from_utf8(frame(data)).unwrap()
}
impl WebViewSession {
    pub fn new(app: impl Into<String>, session_id: u64, generation: u64) -> Self {
        Self::init(app.into(), session_id, generation, false)
    }
    fn init(app: String, sid: u64, generation: u64, web: bool) -> Self {
        let mut state = loan(36 + app.len());
        assert_eq!(
            wv_init(sid, generation, web, app.as_bytes(), &mut state).unwrap() as usize,
            state.len()
        );
        Self {
            state,
            borrowed: Default::default(),
        }
    }
    fn info(&self, i: u32) -> u64 {
        wv_info(&self.state, i).unwrap()
    }
    fn app(&self) -> &str {
        text(&mut &self.state[32..])
    }
    fn gate(&self, persistent: bool) -> ViewResult {
        match wv_host(&self.state, persistent).unwrap() {
            0 => Ok(()),
            1 => Err(WebViewError::Destroyed),
            2 => Err(WebViewError::DeclaredRefusal(
                WEB_PARTITIONED_REFUSAL.into(),
            )),
            _ => unreachable!(),
        }
    }
    fn row(&self, h: WebViewHandle) -> Option<&[u8]> {
        let p = wv_session(&self.state, h.session_id, h.generation, h.view_id).unwrap() as usize;
        (p != 0).then(|| frame(&mut &self.state[p..]))
    }
    fn policy_url(&self, h: WebViewHandle) -> Option<(&[u8], &str)> {
        let mut fields = &self.row(h)?[16..];
        frame(&mut fields);
        frame(&mut fields);
        Some((frame(&mut fields), text(&mut fields)))
    }
    fn publish(&mut self, mut dst: Vec<u8>, n: i64) {
        dst.truncate(n.try_into().expect("K refused session buffer"));
        self.borrowed.take();
        self.state = dst;
    }
    fn mount(
        &mut self,
        key: Option<&str>,
        origin: &str,
        policy: &[u8],
        url: &str,
    ) -> ViewResult<WebViewHandle> {
        let id = key.unwrap_or_default();
        let mut dst =
            loan(self.state.len() + id.len() + origin.len() + policy.len() + url.len() + 36);
        let n = wv_mount(
            &self.state,
            key.is_none(),
            id.as_bytes(),
            origin.as_bytes(),
            policy,
            url.as_bytes(),
            &mut dst,
        )
        .unwrap();
        if n == -2 {
            return Err(WebViewError::Destroyed);
        }
        self.publish(dst, n);
        Ok(WebViewHandle {
            session_id: self.info(0),
            generation: self.info(1),
            view_id: self.info(3),
        })
    }
    pub fn attach_persistent(
        &mut self,
        store: &PartitionStore,
        g: &SessionGrants,
        key: PartitionKey,
        origin: &str,
    ) -> ViewResult<WebViewHandle> {
        self.gate(false)?;
        store.ensure_persistent_for_attach(self.app(), g, &key)?;
        self.mount(Some(&key.partition_id), origin, &[], "")
    }
    pub fn create_ephemeral(&mut self, origin: &str) -> ViewResult<(WebViewHandle, PartitionKind)> {
        let h = self.mount(None, origin, &[], "")?;
        Ok((h, self.partition_of(h).unwrap().clone()))
    }
    fn change(
        &mut self,
        h: WebViewHandle,
        op: u32,
        value: u32,
        origin: &str,
        data: &str,
        payload: &[u8],
    ) -> ViewResult {
        let mut dst = loan(self.state.len() + 12 + origin.len() + data.len() + payload.len());
        let n = wv_update(
            &self.state,
            h.session_id,
            h.generation,
            h.view_id,
            op,
            value,
            origin.as_bytes(),
            data.as_bytes(),
            payload,
            &mut dst,
        )
        .unwrap();
        if n == -5 {
            return Err(WebViewError::UnknownHandle(h));
        }
        if n <= -6 {
            return Err(WebViewError::MessageOriginRefused {
                expected: origin.into(),
                actual: text(&mut &self.state[usize::try_from(-6 - n).unwrap()..]).into(),
            });
        }
        self.publish(dst, n);
        Ok(())
    }
    pub fn set_current_origin(&mut self, h: WebViewHandle, origin: &str) -> ViewResult {
        self.change(h, 0, 0, origin, "", &[])
    }
    pub fn post_isolated_message(
        &mut self,
        h: WebViewHandle,
        expected: &str,
        channel: &str,
        payload: Json,
    ) -> ViewResult {
        self.change(
            h,
            2,
            0,
            expected,
            channel,
            &serde_json::to_vec(&payload).unwrap(),
        )
    }
    pub fn set_zoom(&mut self, h: WebViewHandle, percent: u32) -> ViewResult {
        self.change(h, 3, percent, "", "", &[])
    }
    pub fn delegate_permission(
        &mut self,
        h: WebViewHandle,
        perm: DelegatedPermission,
    ) -> ViewResult {
        self.change(h, 4, perm as u32, "", "", &[])
    }
    pub fn live_count(&self) -> usize {
        usize::try_from(self.info(3)).unwrap()
    }
    fn projection(&self, h: WebViewHandle) -> Option<&Projection> {
        self.row(h)?;
        let all = self.borrowed.get_or_init(|| {
            let mut rows = &self.state[32..];
            let app = text(&mut rows);
            let mut result = vec![];
            while !rows.is_empty() {
                let row = frame(&mut rows);
                let serial = u64::from_le_bytes(row[..8].try_into().unwrap());
                let mut fields = &row[16..];
                let key = text(&mut fields);
                let partition = match serial {
                    0 => PartitionKind::Persistent(PartitionKey {
                        app_id: app.into(),
                        partition_id: key.into(),
                    }),
                    n => PartitionKind::Ephemeral {
                        session_id: self.info(0),
                        ephemeral_id: n,
                    },
                };
                for _ in 0..3 {
                    frame(&mut fields);
                }
                let mut messages = vec![];
                while !fields.is_empty() {
                    messages.push(IsolatedMessage {
                        origin: text(&mut fields).into(),
                        channel: text(&mut fields).into(),
                        payload: serde_json::from_slice(frame(&mut fields)).unwrap(),
                    })
                }
                result.push(Projection {
                    partition,
                    messages,
                });
            }
            result
        });
        all.get(usize::try_from(h.view_id).ok()? - 1)
    }
    pub fn partition_of(&self, h: WebViewHandle) -> Option<&PartitionKind> {
        Some(&self.projection(h)?.partition)
    }
    pub fn messages(&self, h: WebViewHandle) -> Option<&[IsolatedMessage]> {
        Some(&self.projection(h)?.messages)
    }
    pub fn destroy(&mut self) {
        let n = wv_destroy(&mut self.state).unwrap();
        self.borrowed.take();
        self.state.truncate(n as usize);
        self.state.shrink_to_fit();
    }
}
