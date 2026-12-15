use crate::diagnostic::{bytes, Effects, Fields};
use exact_diag::Diagnostic;
use exact_session_host::{BuildInput, BuildRecord, BuildStatus, BuildStep};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use web_records_k::ffi as k;

pub struct Recording<'a> {
    pub toolchain: &'a str,
    pub previous: Option<&'a Path>,
}

pub(crate) struct Receipt {
    toolchain: String,
    app: PathBuf,
    key: String,
    previous: Option<String>,
    changes: Vec<u8>,
    inputs: Vec<u8>,
    wasm: Option<String>,
    urls: Vec<u8>,
    started: Instant,
}

type Directory = crate::assets::FileKey;

fn directory(path: &Path) -> io::Result<Directory> {
    let stamp = crate::assets::Stamp::read(path, true)?;
    if !stamp.is_dir {
        return Err(io::ErrorKind::NotADirectory.into());
    }
    Ok(stamp.key)
}

fn sidecar(path: &Path, (d, i, s, n): Directory) -> PathBuf {
    let name = bytes(|dst| k::web_records_sidecar(d, i, s, n, dst));
    path.with_file_name(String::from_utf8(name).unwrap())
}

pub fn refusal(message: impl Into<String>) -> Diagnostic {
    let msg = message.into();
    crate::diagnostic::unpack(&bytes(|dst| {
        k::web_records_build_refusal(msg.as_bytes(), dst)
    }))
}

fn io_message(code: u32, detail: &str) -> String {
    String::from_utf8(bytes(|dst| k::web_records_io(code, detail.as_bytes(), dst))).unwrap()
}

struct Previous {
    build: BuildRecord,
    digest: Option<String>,
    urls: Vec<String>,
    old: Vec<u8>,
}
fn change(f: &mut Fields) -> BuildInput {
    BuildInput {
        file: f.text(),
        range: (!f.absent()).then(|| std::array::from_fn(|_| f.number() as u32)),
    }
}
fn previous(data: &[u8]) -> Previous {
    let mut f = Fields::record(data);
    let target = f.text();
    let key = f.text();
    let previous_key = f.optional();
    let name = f.text();
    let status = match f.text().as_str() {
        "rebuilt" => BuildStatus::Rebuilt,
        _ => unreachable!(),
    };
    let reason = f.optional();
    let elapsed_ms = (!f.absent()).then(|| f.number());
    let inputs = (0..f.number()).map(|_| change(&mut f)).collect();
    let step = BuildStep {
        name,
        status,
        inputs,
        #[cfg(not(target_os = "ios"))]
        reason,
        #[cfg(not(target_os = "ios"))]
        elapsed_ms,
    };
    let digest = f.optional();
    let urls = (0..f.number()).map(|_| f.text()).collect();
    let mut old = vec![];
    for _ in 0..f.number() {
        row(&mut old, &f.text(), f.number() as u8, f.text().as_bytes());
    }
    #[cfg(not(target_os = "ios"))]
    let publication = (!f.absent()).then(|| {
        let selection = (0..f.number()).map(|_| (f.text(), f.text())).collect();
        exact_session_host::BuildPublication {
            selection,
            cache_key: f.text(),
            executable_bytes: f.number(),
            bundle_bytes: f.number(),
            open_reused: (!f.absent()).then(|| f.number() != 0),
            reinstalled: f.number() != 0,
            plan_replaced_in_place: (!f.absent()).then(|| change(&mut f)),
            live_plan_revision: (!f.absent()).then(|| f.number()),
        }
    });
    let build = BuildRecord {
        target,
        key,
        previous_key,
        steps: vec![step],
        #[cfg(not(target_os = "ios"))]
        publication,
    };
    Previous {
        build,
        digest,
        urls,
        old,
    }
}

fn read(out: &Path, app: Option<&Path>, toolchain: &str) -> Result<Previous, String> {
    let mut owner = Effects::new(5);
    let mut target = PathBuf::new();
    let mut stamp = Directory::default();
    let mut input = vec![];
    let mut detail = String::new();
    let mut reply = vec![];
    let mut status = [0; 2];
    while owner.op != 0 {
        let mut count = 0;
        let mut code = 0;
        let result = match owner.op {
            5 => out.canonicalize().map(|p| target = p),
            6 => directory(&target).map(|key| stamp = key),
            7 => fs::read(sidecar(&target, stamp)).map(|data| {
                count = data.len();
                input = data;
            }),
            8 | 9 => {
                let (d, i, s, n) = stamp;
                let path = if owner.op == 9 {
                    app.map(Path::canonicalize)
                } else {
                    None
                };
                let (mode, name) = match &path {
                    Some(Ok(p)) => (1, p.to_str().unwrap_or_default()),
                    _ if app.is_some() => (2, ""),
                    _ => (0, ""),
                };
                reply = bytes(|dst| {
                    k::web_build_record_why(
                        &input,
                        toolchain.as_bytes(),
                        name.as_bytes(),
                        target.to_str().unwrap_or_default().as_bytes(),
                        mode,
                        d,
                        i,
                        s,
                        n,
                        &mut status,
                        dst,
                    )
                });
                if owner.op == 8 {
                    code = status[1];
                }
                Ok(())
            }
            _ => unreachable!(),
        };
        if let Err(e) = result {
            code = if e.kind() == io::ErrorKind::NotFound {
                1
            } else {
                2
            };
            detail = e.to_string();
        }
        owner.complete(code, count);
    }
    match owner.status() {
        0 => {}
        5 => return Err(io_message(1, &detail)),
        _ => return Err(io_message(0, "")),
    }
    if status[0] != 0 {
        return Err(String::from_utf8(reply).unwrap());
    }
    Ok(previous(&input))
}

pub fn why(out: &Path, app: Option<&Path>, toolchain: &str) -> Result<BuildRecord, String> {
    read(out, app, toolchain).map(|p| p.build)
}

fn field(buf: &mut Vec<u8>, s: &[u8]) {
    buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    buf.extend(s);
}

fn row(buf: &mut Vec<u8>, k: &str, tag: u8, v: &[u8]) {
    field(buf, k.as_bytes());
    buf.push(tag);
    field(buf, v);
}

impl Receipt {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        recording: &Recording<'_>,
        key: &str,
        app: PathBuf,
        inputs: BTreeMap<String, Vec<u8>>,
        assets: &crate::assets::Cache,
        wasm: Option<&str>,
        plan: &crate::plan::Plan,
        enumerated_urls: Vec<String>,
    ) -> Result<Self, Box<Diagnostic>> {
        let mut old = vec![];
        let mut previous = None;
        let mut old_digest: Option<String> = None;
        if let Some(out) = recording.previous {
            let prior = read(out, Some(&app), recording.toolchain).map_err(refusal)?;
            previous = Some(prior.build.key);
            crate::static_pages::check_url_continuity(plan, &prior.urls, &enumerated_urls)?;
            old_digest = prior.digest;
            old = prior.old;
        }
        let mut raw = vec![];
        let mut media = vec![];
        for (file, v) in inputs {
            row(&mut raw, &file, 0, &v);
        }
        for (file, v) in assets {
            row(&mut media, file, 2, v.digest.as_bytes());
        }
        let mut changes = vec![];
        let mut len = [0];
        let encoded = bytes(|dst| {
            changes.resize(dst.len(), 0);
            k::web_records_inputs(
                &raw,
                &media,
                &old,
                previous.is_some(),
                old_digest.is_some(),
                old_digest.as_deref().unwrap_or_default().as_bytes(),
                wasm.is_some(),
                wasm.unwrap_or_default().as_bytes(),
                &mut changes,
                &mut len,
                dst,
            )
        });
        changes.truncate(len[0] as usize);
        let mut urls = vec![];
        for url in enumerated_urls {
            field(&mut urls, url.as_bytes());
        }
        let mut clock = Effects::new(10);
        let started = Instant::now();
        clock.complete(0, 0);
        assert_eq!(clock.op, 0);
        Ok(Self {
            toolchain: recording.toolchain.into(),
            app,
            key: key.into(),
            previous,
            changes,
            inputs: encoded,
            wasm: wasm.map(str::to_owned),
            urls,
            started,
        })
    }

    pub(crate) fn stage(
        self,
        out: &Path,
        stage: &Path,
    ) -> Result<tempfile::TempPath, Box<Diagnostic>> {
        let mut owner = Effects::new(if cfg!(target_os = "ios") { 12 } else { 11 });
        let mut elapsed = 0;
        let mut parent = PathBuf::new();
        let mut target = PathBuf::new();
        let mut stamp = Directory::default();
        let mut staged = None;
        let mut name = PathBuf::new();
        let mut output = None;
        let mut detail = String::new();
        let mut data = vec![];
        while owner.op != 0 {
            let mut count = 0;
            let response: Result<(), String> = match owner.op {
                11 => {
                    elapsed = self.started.elapsed().as_millis() as u64;
                    Ok(())
                }
                12 => stage
                    .parent()
                    .unwrap()
                    .canonicalize()
                    .map(|p| parent = p)
                    .map_err(|e| e.to_string()),
                13 => out
                    .file_name()
                    .map(|leaf| target = parent.join(leaf))
                    .ok_or_else(|| io_message(4, "")),
                14 => target.to_str().map(|_| ()).ok_or_else(|| io_message(5, "")),
                15 => directory(stage)
                    .map(|d| stamp = d)
                    .map_err(|e| e.to_string()),
                16 => tempfile::NamedTempFile::new_in(&parent)
                    .map(|f| staged = Some(f))
                    .map_err(|e| e.to_string()),
                17 => self
                    .app
                    .to_str()
                    .map(|app| {
                        let (d, i, s, n) = stamp;
                        data = bytes(|dst| {
                            k::web_records_stage(
                                self.toolchain.as_bytes(),
                                app.as_bytes(),
                                target.to_str().unwrap().as_bytes(),
                                self.key.as_bytes(),
                                self.previous.as_deref().unwrap_or_default().as_bytes(),
                                self.previous.is_some(),
                                &self.changes,
                                &self.inputs,
                                self.wasm.as_deref().unwrap_or_default().as_bytes(),
                                self.wasm.is_some(),
                                &self.urls,
                                d,
                                i,
                                s,
                                n,
                                !cfg!(target_os = "ios"),
                                elapsed,
                                dst,
                            )
                        });
                    })
                    .ok_or_else(|| io_message(6, "")),
                18 => staged
                    .as_mut()
                    .unwrap()
                    .write_all(&data)
                    .map(|_| count = data.len())
                    .map_err(|e| e.to_string()),
                19 => staged.as_mut().unwrap().flush().map_err(|e| e.to_string()),
                20 => {
                    name = sidecar(&target, stamp);
                    staged
                        .take()
                        .unwrap()
                        .persist_noclobber(&name)
                        .map(drop)
                        .map_err(|e| {
                            let reason = e.to_string();
                            staged = Some(e.file);
                            reason
                        })
                }
                21 => tempfile::TempPath::try_from_path(&name)
                    .map(|p| output = Some(p))
                    .map_err(|e| e.to_string()),
                22 => {
                    drop(staged.take());
                    Ok(())
                }
                _ => unreachable!(),
            };
            let status = match response {
                Ok(()) => 0,
                Err(e) => {
                    detail = e;
                    2
                }
            };
            owner.complete(status, count);
        }
        if owner.status() != 0 {
            return Err(write_refusal(detail));
        }
        Ok(output.unwrap())
    }
}
fn write_refusal(error: impl std::fmt::Display) -> Box<Diagnostic> {
    let detail = error.to_string();
    let mut msg = vec![0; detail.len() + 64];
    let json = bytes(|dst| k::web_records_write_error(detail.as_bytes(), &mut msg, dst));
    crate::diagnostic::unpack(&json).into()
}
