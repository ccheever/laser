use crate::diagnostic::bytes;
use exact_diag::Diagnostic;
use exact_session_host::BuildRecord;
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
    serde_json::from_slice(&bytes(|dst| {
        k::web_records_build_refusal(msg.as_bytes(), dst)
    }))
    .unwrap()
}

fn io_message(code: u32, detail: &str) -> String {
    String::from_utf8(bytes(|dst| k::web_records_io(code, detail.as_bytes(), dst))).unwrap()
}

fn read(out: &Path, app: Option<&Path>, toolchain: &str) -> Result<(BuildRecord, Vec<u8>), String> {
    let out = out.canonicalize().map_err(|_| io_message(0, ""))?;
    let stamp = directory(&out).map_err(|_| io_message(0, ""))?;
    let (d, i, s, n) = stamp;
    let input = fs::read(sidecar(&out, stamp)).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => io_message(0, ""),
        _ => io_message(1, &e.to_string()),
    })?;
    let app = app.map(Path::canonicalize);
    let (mode, name) = match &app {
        None => (0, ""),
        Some(Ok(path)) => (1, path.to_str().unwrap_or_default()),
        Some(Err(_)) => (2, ""),
    };
    let mut status = [0];
    let reply = bytes(|dst| {
        k::web_build_record_why(
            &input,
            toolchain.as_bytes(),
            name.as_bytes(),
            out.to_str().unwrap_or_default().as_bytes(),
            mode,
            d,
            i,
            s,
            n,
            &mut status,
            dst,
        )
    });
    if status[0] != 0 {
        return Err(String::from_utf8(reply).unwrap());
    }
    let build =
        serde_json::from_slice(&reply).map_err(|_| "The build record is truncated or invalid")?;
    Ok((build, input))
}

pub fn why(out: &Path, app: Option<&Path>, toolchain: &str) -> Result<BuildRecord, String> {
    read(out, app, toolchain).map(|p| p.0)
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
            let (build, doc) = read(out, Some(&app), recording.toolchain).map_err(refusal)?;
            previous = Some(build.key);
            let mut value: serde_json::Value = serde_json::from_slice(&doc).unwrap();
            let before: Vec<String> =
                serde_json::from_value(value["enumerated_urls"].take()).unwrap_or_default();
            crate::static_pages::check_url_continuity(plan, &before, &enumerated_urls)?;
            old_digest = serde_json::from_value(value["app_data_wasm_sha256"].take()).unwrap();
            for (file, v) in value["inputs"].as_object().unwrap() {
                if let Some(text) = v["text"].as_str() {
                    row(&mut old, file, 1, text.as_bytes());
                } else {
                    row(&mut old, file, 2, v["binary"].as_str().unwrap().as_bytes());
                }
            }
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
        Ok(Self {
            toolchain: recording.toolchain.into(),
            app,
            key: key.into(),
            previous,
            changes,
            inputs: encoded,
            wasm: wasm.map(str::to_owned),
            urls,
            started: Instant::now(),
        })
    }

    pub(crate) fn stage(
        self,
        out: &Path,
        stage: &Path,
    ) -> Result<tempfile::TempPath, Box<Diagnostic>> {
        let elapsed = self.started.elapsed().as_millis() as u64;
        let parent = stage
            .parent()
            .unwrap()
            .canonicalize()
            .map_err(write_refusal)?;
        let out = parent.join(
            out.file_name()
                .ok_or_else(|| write_refusal("missing output name"))?,
        );
        let target = out
            .to_str()
            .ok_or_else(|| write_refusal("use a UTF-8 output path"))?;
        let (d, i, s, n) = directory(stage).map_err(write_refusal)?;
        let mut staged = tempfile::NamedTempFile::new_in(parent).map_err(write_refusal)?;
        let app = self
            .app
            .to_str()
            .ok_or_else(|| write_refusal("path contains invalid UTF-8 characters"))?;
        let data = bytes(|dst| {
            k::web_records_stage(
                self.toolchain.as_bytes(),
                app.as_bytes(),
                target.as_bytes(),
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
        staged.write_all(&data).map_err(write_refusal)?;
        staged.flush().map_err(write_refusal)?;
        let name = sidecar(&out, (d, i, s, n));
        staged.persist_noclobber(&name).map_err(write_refusal)?;
        tempfile::TempPath::try_from_path(name).map_err(write_refusal)
    }
}

fn write_refusal(error: impl std::fmt::Display) -> Box<Diagnostic> {
    crate::diagnostic::refusal(
        crate::diagnostic::IO,
        io_message(2, &error.to_string()),
        "Choose a fresh output in a writable directory",
    )
    .into()
}
