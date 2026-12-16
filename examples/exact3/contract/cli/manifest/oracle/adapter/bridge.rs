use super::*;
use serde_json::Value;

use manifest_k::{bindings, grant};
pub(crate) fn call(op: u32, input: &Value) -> Result<Value, String> {
    request(op, input, "", "", None)
}
pub(super) fn request(
    op: u32,
    input: &Value,
    platform: &str,
    lang: &str,
    variable: Option<&str>,
) -> Result<Value, String> {
    let env = variable.and_then(std::env::var_os);
    let bytes = env.as_ref().map_or(&[][..], |s| s.as_encoded_bytes());
    let source = serde_json::to_vec(input).unwrap();
    let mut scratch = vec![0; source.len()];
    let mut output = vec![0; source.len().saturating_add(256).min(u32::MAX as usize)];
    loop {
        let n = if op == 31 {
            bindings::cli_manifest_tables(&source, &mut scratch, &mut output)
        } else {
            bindings::cli_manifest_query(
                op,
                &source,
                platform.as_bytes(),
                lang.as_bytes(),
                bytes,
                env.is_some(),
                &mut scratch,
                &mut output,
            )
        }
        .unwrap();
        if n == -1 {
            let size = output.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(size > output.len());
            output.resize(size, 0);
            continue;
        }
        assert!(n > 0, "invalid manifest reply {n}");
        output.truncate(n as usize);
        if output[0] == b'!' {
            return Err(String::from_utf8(output[1..].to_vec()).unwrap());
        }
        return Ok(serde_json::from_slice(&output).unwrap());
    }
}
pub(super) fn text(v: &Value) -> String {
    v.as_str().unwrap().into()
}
pub(super) fn optional(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}
fn array(v: &Value) -> &[Value] {
    v.as_array().unwrap()
}
fn strings(v: &Value) -> Vec<String> {
    array(v).iter().map(text).collect()
}

fn configuration(v: &Value) -> Option<Configuration> {
    if v.is_null() {
        return None;
    }
    Some(Configuration {
        title: text(&v["title"]),
        description: optional(&v["description"]),
        parameters: array(&v["parameters"])
            .iter()
            .map(|p| Parameter {
                name: text(&p["name"]),
                title: text(&p["title"]),
                values: array(&p["values"])
                    .iter()
                    .map(|c| (text(&c["value"]), text(&c["title"])))
                    .collect(),
                default: text(&p["default"]),
            })
            .collect(),
    })
}
pub(super) fn widgets(m: &Manifest) -> Result<Vec<Widget>, String> {
    Ok(array(&call(1, &m.json)?)
        .iter()
        .map(|r| Widget {
            kind: text(&r[0]),
            title: optional(&r[1]),
            description: optional(&r[2]),
            families: strings(&r[3]),
            watch_families: strings(&r[4]),
            component: text(&r[5]),
            props: text(&r[6]),
            refresh: text(&r[7]),
            requires_secrets: r[8].as_bool().unwrap(),
            preview: r[9].clone(),
            configuration: configuration(&r[10]),
        })
        .collect())
}
pub(super) fn activities(m: &Manifest) -> Result<Vec<Activity>, String> {
    Ok(array(&call(2, &m.json)?)
        .iter()
        .map(|r| Activity {
            kind: text(&r[0]),
            title: optional(&r[1]),
            description: optional(&r[2]),
            component: text(&r[3]),
            state: text(&r[4]),
            preview: r[5].clone(),
            push: r[6].as_bool().unwrap(),
            frequent: r[7].as_bool().unwrap(),
        })
        .collect())
}
pub(super) fn watch(m: &Manifest) -> Result<Option<WatchEntry>, String> {
    let r = call(3, &m.json)?;
    Ok((!r.is_null()).then(|| WatchEntry {
        source: text(&r[0]),
        component: text(&r[1]),
    }))
}
pub(super) fn grant_text(a: &AuthManifest) -> String {
    let mut dst = vec![0; a.secret.len() + 12];
    let len = grant::cli_auth_manifest_secret_grant(a.secret.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(len).unwrap());
    String::from_utf8(dst).unwrap()
}
pub(super) fn construct(e: &crate::CompileError) -> Option<&str> {
    let n = grant::cli_compile_error_auth_required_construct(e.id.as_bytes(), e.message.as_bytes())
        .unwrap();
    (n >= 0).then(|| &e.message[n as usize..])
}
pub(super) fn auth(m: &Manifest) -> Result<Option<AuthManifest>, String> {
    let r = call(4, &m.json)?;
    Ok((!r.is_null()).then(|| AuthManifest {
        issuer: text(&r[0]),
        authorization_endpoint: text(&r[1]),
        token_endpoint: text(&r[2]),
        client_id: text(&r[3]),
        scopes: strings(&r[4]),
        callback: text(&r[5]),
        secret: text(&r[6]),
    }))
}
pub(super) fn web(v: &Value) -> Result<Option<WebAuth>, String> {
    let r = call(5, v)?;
    Ok((!r.is_null()).then(|| WebAuth {
        issuer: text(&r[0]),
        session: text(&r[1]),
        sign_in: text(&r[2]),
        sign_out: text(&r[3]),
    }))
}
pub(super) fn web_refusal(v: &Value) -> Option<(String, &'static str)> {
    let msg = call(6, v).err()?;
    let fix = match msg.as_bytes()[0] {
        1 => WEB_FIX,
        2 => WEB_PATHS,
        _ => panic!(),
    };
    Some((
        msg[1..]
            .strip_suffix(fix)
            .unwrap()
            .strip_suffix(". ")
            .unwrap()
            .into(),
        fix,
    ))
}
pub(super) fn static_word(v: &Value) -> &'static str {
    [
        "native", "tiered", "wasm", "off", "browser", "main", "worker", "cpu", "ink",
    ]
    .into_iter()
    .find(|s| v == *s)
    .unwrap()
}
pub(super) fn placement(m: &Manifest, lang: &str, platform: &str) -> Result<&'static str, String> {
    let var = match lang {
        "typescript" => Some("EXACT_TYPESCRIPT_PLACEMENT"),
        "rust" => Some("EXACT_RUST_PLACEMENT"),
        _ => None,
    };
    Ok(static_word(&request(9, &m.json, platform, lang, var)?))
}
pub(super) fn channel(m: &Manifest) -> Result<(String, Option<String>), String> {
    let r = request(16, &m.json, "", "", Some("EXACT_APPDROP_ORIGIN"))?;
    Ok((text(&r[0]), optional(&r[1])))
}

pub(super) fn configuration_json(c: &Configuration) -> Value {
    let params = c
        .parameters
        .iter()
        .map(|p| {
            let values = p
                .values
                .iter()
                .map(|(value, title)| serde_json::json!({"value":value,"title":title}))
                .collect::<Vec<_>>();
            serde_json::json!({"name":p.name,"title":p.title,"default":p.default,"values":values})
        })
        .collect::<Vec<_>>();
    call(
        25,
        &serde_json::json!({"title":c.title,"description":c.description,"parameters":params}),
    )
    .unwrap()
}

pub(super) fn diagnostics(v: &Value, path: &Path) -> Vec<crate::PreflightDiagnostic> {
    array(v)
        .iter()
        .map(|d| crate::PreflightDiagnostic {
            code: text(&d[0]),
            file: path.into(),
            pointer: text(&d[1]),
            name: optional(&d[2]),
            remedy: text(&d[3]),
        })
        .collect()
}

type Input = Result<Option<Vec<u8>>, String>;
fn capture(input: &Input) -> (&[u8], u32) {
    match input {
        Ok(Some(bytes)) => (bytes, 1),
        Ok(None) => (b"", 0),
        Err(why) => (why.as_bytes(), 2),
    }
}
pub(super) fn inspect_bytes(dir: &Path, path: std::path::PathBuf, input: Input) -> Inspected {
    let canonical = dir.canonicalize().unwrap_or_else(|_| dir.to_owned());
    let folder = canonical
        .file_name()
        .map_or(&b"app"[..], |s| s.as_encoded_bytes());
    let (source, status) = capture(&input);
    let mut scratch = vec![0; source.len()];
    let mut out = vec![0; source.len().saturating_add(256).min(u32::MAX as usize)];
    loop {
        let n = bindings::cli_inspect(source, folder, status, &mut scratch, &mut out).unwrap();
        if n == -1 {
            let size = out.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(size > out.len());
            out.resize(size, 0);
            continue;
        }
        assert!(n > 0, "invalid inspection reply {n}");
        let mut v: Value = serde_json::from_slice(&out[..n as usize]).unwrap();
        let m = Manifest {
            json: v[0].take(),
            id: text(&v[1]),
            name: text(&v[2]),
            declared: v[3].as_bool().unwrap(),
        };
        let errors = diagnostics(&v[4], &path);
        return (m, path, errors, input.ok().flatten().unwrap_or_default());
    }
}

use manifest_k::publication as io_k;

fn reply(mut write: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut dst = vec![0; 256];
    loop {
        match write(&mut dst) {
            -1 => {
                let cap = dst.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(cap > dst.len());
                dst.resize(cap, 0);
            }
            size => {
                dst.truncate(size.try_into().expect("manifest output"));
                return String::from_utf8(dst).unwrap();
            }
        }
    }
}

pub(super) fn read(
    policy: Option<&mut crate::workspace_policy::ActivePolicy>,
    root: &Path,
    path: &Path,
) -> Input {
    match crate::workspace_policy::read_app_bytes(policy, root, path) {
        Ok(data) => Ok(Some(data)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => {
            let why = e.to_string();
            Err(reply(|d| io_k::cli_manifest_io(why.as_bytes(), d).unwrap()))
        }
    }
}

pub(super) fn finish(
    (manifest, path, errors, bytes): Inspected,
) -> Result<(Manifest, Vec<u8>), String> {
    let mut fields = Vec::new();
    let mut ends = Vec::new();
    for error in &errors {
        for field in [&error.pointer, &error.remedy] {
            fields.extend_from_slice(field.as_bytes());
            ends.push(u32::try_from(fields.len()).unwrap());
        }
    }
    let refusal = reply(|d| {
        io_k::cli_manifest_finish(path.as_os_str().as_encoded_bytes(), &fields, &ends, d).unwrap()
    });
    if refusal.is_empty() {
        Ok((manifest, bytes))
    } else {
        Err(refusal)
    }
}

enum Publication {
    Document(Inspected),
    Stale(bool),
}

fn publish(
    mode: u32,
    dir: &Path,
    mut policy: Option<&mut crate::workspace_policy::ActivePolicy>,
    captured: Option<&[u8]>,
) -> Publication {
    let mut input: Input = Ok(captured.map(<[u8]>::to_vec));
    let mut receipt = None;
    let mut exists = false;
    let mut current = false;
    let mut last = 0;
    let mut buffer = [0; 64];
    loop {
        let (_, status) = capture(&input);
        let action =
            io_k::cli_manifest_next(mode, last, status, exists, current, &mut buffer).unwrap();
        assert!(action >= 0);
        last = (action & 255) as u32;
        let path = dir.join(std::str::from_utf8(&buffer[..(action >> 8) as usize]).unwrap());
        match last {
            1 | 4 => input = read_manifest(policy.as_deref_mut(), dir, &path),
            2 => exists = path.is_file(),
            3 => {
                receipt = read_manifest(policy.as_deref_mut(), dir, &path)
                    .ok()
                    .flatten()
            }
            5 | 6 => return Publication::Document(Manifest::inspect_bytes(dir, path, input)),
            7 | 8 => return Publication::Stale(last == 8),
            9 => {
                current = Manifest::generated_matches(
                    input.as_ref().ok().and_then(|v| v.as_deref()),
                    receipt.as_deref(),
                )
            }
            _ => unreachable!(),
        }
    }
}

pub(super) fn document(
    mode: u32,
    dir: &Path,
    policy: Option<&mut crate::workspace_policy::ActivePolicy>,
    bytes: Option<&[u8]>,
) -> Inspected {
    let Publication::Document(result) = publish(mode, dir, policy, bytes) else {
        unreachable!()
    };
    result
}

pub(super) fn stale(dir: &Path) -> bool {
    let Publication::Stale(result) = publish(1, dir, None, None) else {
        unreachable!()
    };
    result
}

pub(super) fn borrowed<'a>(m: &'a Manifest, op: u32, platform: &str) -> Option<&'a str> {
    let v = request(op, &m.json, platform, "", None).unwrap();
    let wanted = v.as_str()?;
    // Reborrow the string from the original serde store with the K-selected value.
    let from_app = &m.json["app"];
    [
        &from_app["version"],
        &from_app["buildNumber"],
        &m.json["host"][platform]["buildNumber"],
    ]
    .into_iter()
    .filter_map(Value::as_str)
    .find(|&s| s == wanted)
}

pub(super) fn streams(
    m: &Manifest,
    root: Option<&contract_syntax::Component>,
) -> Result<Vec<(String, EventStream)>, String> {
    let mut args = serde_json::json!({});
    if let Some(entries) = m.json.get("event_streams") {
        args["event_streams"] = entries.clone();
    }
    if let Some(c) = root {
        args["root"] = serde_json::json!({"resources":c.resources.iter().map(|r|&r.name).collect::<Vec<_>>(),"actions":c.actions.iter().map(|a|&a.name).collect::<Vec<_>>()});
    }
    Ok(array(&call(26, &args)?)
        .iter()
        .map(|row| {
            (
                text(&row[0]),
                EventStream {
                    on_event: text(&row[1]),
                    on_open: optional(&row[2]),
                    on_end: optional(&row[3]),
                    idle_ms: row[4].as_u64(),
                },
            )
        })
        .collect())
}
pub(super) fn locals(m: &Manifest) -> Vec<&str> {
    let selected = call(20, &m.json).unwrap();
    let items = m.json["link"].as_array();
    array(&selected)
        .iter()
        .map(|v| {
            items
                .unwrap()
                .iter()
                .find(|x| *x == v)
                .unwrap()
                .as_str()
                .unwrap()
        })
        .collect()
}

// The compiler owns the live File, Plan and Sources. Pass span handles
// instead of line numbers so aliases retain their source ID and columns.
use contract_syntax::{File, Span};

fn account_input(manifest: Option<&Value>) -> Value {
    let mut args = serde_json::json!({});
    if let Some(auth) = manifest.and_then(|m| m.get("auth")) {
        args["auth"] = auth.clone();
    }
    args
}

fn account_row(row: &Value, span: Span, file: Option<&Path>) -> crate::CompileError {
    crate::CompileError {
        pass: match row[0].as_str().unwrap() {
            "target" => "target",
            "app" => "app",
            _ => unreachable!(),
        },
        id: text(&row[1]),
        message: text(&row[2]),
        span,
        file: file.map(Into::into),
        related: Box::new([]),
    }
}

pub(super) fn web_account_of(
    plan: &exact_plan::Plan,
    json: Option<&Value>,
    input: &Path,
) -> Option<crate::CompileError> {
    let mut args = account_input(json);
    args["call"] = serde_json::json!(plan.account_call());
    let rows = call(28, &args).unwrap();
    rows.get(0)
        .map(|row| account_row(row, Span::default(), Some(input)))
}

pub(super) fn imported(root: &Path, file: &File) -> Option<crate::CompileError> {
    let mut spans = vec![Span::default()];
    let children = file
        .components
        .iter()
        .skip(1)
        .map(|c| {
            c.resources
                .iter()
                .map(|r| {
                    spans.push(r.span);
                    serde_json::json!([r.source, spans.len() - 1, r.span.source_id])
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut args = serde_json::json!({"children":children});
    // A nonempty candidate batch asks for the manifest. Avoid opening
    // app.json for a graph with no imported account.
    call(29, &args).unwrap().get(0)?;
    let document = Manifest::read(root).ok()?;
    if let Some(auth) = document.json.get("auth") {
        args["auth"] = auth.clone();
    }
    let rows = call(29, &args).unwrap();
    let row = rows.get(0)?;
    Some(account_row(
        row,
        spans[row[3].as_u64().unwrap() as usize],
        None,
    ))
}

pub(super) fn check_build(
    input: &Path,
    root: &Path,
    file: &File,
    plan: &exact_plan::Plan,
    manifest: Option<&Manifest>,
    sources: &crate::sources::Sources,
) -> Result<(), Vec<crate::CompileError>> {
    let mut spans = vec![Span::default(), Span::point(1, 1)];
    let mut handle = |span| {
        spans.push(span);
        spans.len() - 1
    };
    let mut args = account_input(manifest.map(|m| &m.json));
    args["partitions"] = serde_json::json!(
        file.collections()
            .iter()
            .map(|decl| decl.partition.map(|p| handle(p.span)))
            .collect::<Vec<_>>()
    );
    args["root_span"] = serde_json::json!(file.components.first().map(|c| handle(c.span)));
    let name = plan.account_call();
    args["call"] = serde_json::json!(name);
    args["usage"] = serde_json::json!(
        name.and_then(|n| crate::grants::source_use(file, n, false))
            .map(&mut handle)
    );
    args["headers"] = serde_json::json!(
        file.sources
            .iter()
            .flat_map(headers)
            .map(|(name, span)| (name, handle(span)))
            .collect::<Vec<_>>()
    );
    let mut rows = call(30, &args).unwrap();
    if rows[0][1] == "app-auth-source-secret" {
        args["kept"] = serde_json::json!(crate::grants::kept_names(root));
        rows = call(30, &args).unwrap();
    }
    let errors = array(&rows)
        .iter()
        .map(|row| {
            let span = spans[row[3].as_u64().unwrap() as usize];
            let path = match row[4].as_str().unwrap() {
                "input" => input,
                "source" => sources.path(span),
                _ => unreachable!(),
            };
            account_row(row, span, Some(path))
        })
        .collect::<Vec<_>>();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
fn headers(decl: &contract_syntax::SourceDecl) -> Vec<(&str, Span)> {
    use contract_syntax::SourceWord::{Bare, Number, Quoted};
    let mut data = Vec::new();
    let mut rows = Vec::new();
    let mut field = |s: &str| {
        let start = u32::try_from(data.len()).unwrap();
        data.extend_from_slice(s.as_bytes());
        [start, u32::try_from(s.len()).unwrap()]
    };
    for line in &decl.lines {
        rows.extend(field(&line.key));
        rows.extend([line.span.line, u32::try_from(line.words.len()).unwrap()]);
        for i in 0..4 {
            let (kind, s) = match line.words.get(i) {
                Some(Bare(v)) => (0, v.as_str()),
                Some(Quoted(v)) => (1, v.as_str()),
                Some(Number(v)) => (2, v.as_str()),
                None => (0, ""),
            };
            rows.push(kind);
            rows.extend(field(s));
        }
    }
    let mut result = vec![0; data.len()];
    let count = manifest_k::headers::cl_header_secrets(&data, &rows, &mut result).unwrap();
    result[..count as usize]
        .chunks_exact(3)
        .map(|p| {
            let i = p[0] as usize;
            let line = &decl.lines[i];
            let (Bare(s) | Quoted(s)) = &line.words[1] else {
                unreachable!()
            };
            let start = (p[1] - rows[i * 16 + 8]) as usize;
            (&s[start..start + p[2] as usize], line.span)
        })
        .collect()
}
