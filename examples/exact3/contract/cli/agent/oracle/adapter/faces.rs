//! Tool face adapter for live plans.
use crate::agent_transport::{Table, offset, pack, plan, unpack};
use exact_plan::{Plan, TypesId};
use serde_json::Value;

/// Display one plan type.
pub fn type_text(p: &Plan, ty: TypesId) -> String {
    let (words, data) = plan(p);
    let mut frames = vec![0; 2 * p.types.len() + 2];
    let mut dst = vec![0; 128];
    loop {
        let n = cli_k::cli_type_text(&words, &data, ty.0, &mut frames, &mut dst).unwrap();
        if n == -1 {
            dst.resize(crate::agent_transport::grow(dst.len()), 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
fn signature(p: &Plan, i: usize) -> Table {
    let (words, data) = plan(p);
    let mut frames = vec![0; 2 * p.types.len() + 2];
    let mut used = [0; 3];
    let mut cap = 256;
    loop {
        let mut rows = vec![0; cap];
        let mut buf = vec![0; cap];
        let mut tmp = vec![0; cap];
        let n = cli_k::cli_tool_signature(
            &words,
            &data,
            offset(i),
            &mut frames,
            &mut tmp,
            &mut rows,
            &mut buf,
            &mut used,
        )
        .unwrap();
        if n == -1 {
            cap = crate::agent_transport::grow(cap);
            continue;
        }
        rows.truncate(usize::try_from(n).unwrap());
        buf.truncate(used[1] as usize);
        return (rows, buf);
    }
}
/// Signature of a plan tool.
pub fn tool_signature(p: &Plan, i: usize) -> Value {
    let (rows, bytes) = signature(p, i);
    unpack(&rows, &bytes)
}
/// SHA-256 digest of a tool signature and its face.
pub fn face_digest(p: &Plan, i: usize, face: &Value) -> String {
    let (rows, data) = pack(face);
    let (sig, fields) = signature(p, i);
    let n = rows.len().max(sig.len()) / 6;
    let mut stack = vec![0; 4 * n];
    let mut order = vec![0; n];
    let mut tmp = vec![0; n];
    let cap = crate::agent_transport::digest_capacity(data.len(), fields.len(), 256);
    let mut body = vec![0; cap];
    let mut dst = [0; 64];
    loop {
        let size = cli_k::cli_face_digest(
            &rows, &data, &sig, &fields, &mut stack, &mut order, &mut tmp, &mut body, &mut dst,
        )
        .unwrap();
        if size == -1 {
            body.resize(crate::agent_transport::grow(body.len()), 0);
            continue;
        }
        return std::str::from_utf8(&dst[..usize::try_from(size).unwrap()])
            .unwrap()
            .to_owned();
    }
}
