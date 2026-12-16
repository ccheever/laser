use super::*;
use serde_json::Value;

use manifest_k::{bindings, grant};
fn call(op: u32, input: &Value) -> Result<Value, String> {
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
        let n = bindings::cli_manifest_query(
            op,
            &source,
            platform.as_bytes(),
            lang.as_bytes(),
            bytes,
            env.is_some(),
            &mut scratch,
            &mut output,
        )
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
