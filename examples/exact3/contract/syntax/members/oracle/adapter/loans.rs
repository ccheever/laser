// Variable-length strings travel as disjoint scalar-aligned K calls. No
// writer needs to allocate a four-gigabyte intermediate on the Rust side.
use crate::bridge::text;
use members_ffi as k;

pub const PAGE: usize = 65536;
// A long diagnostic name cannot be in the vocabulary or within the
// twelve-scalar edit search. Its placeholder must have that property too.
const FIELD: &str = "\u{e000}000000000000";
const OTHER: &str = "\u{e001}";

// Only for finite vocabulary queries. A long prefix is still longer than
// every table entry. This is never used to compare two user-provided keys.
pub fn vocabulary(s: &str) -> &[u8] {
    s[..s.floor_char_boundary(s.len().min(PAGE))].as_bytes()
}

fn append(out: &mut String, s: &str, escape: bool) {
    let stride = if escape { 6 } else { 1 };
    let mut pos = 0;
    while pos < s.len() {
        let size = k::cs_mem_window(s.len() as u64, pos as u64, stride).unwrap();
        assert!(size != 0 && size != u32::MAX);
        let end = s.floor_char_boundary(pos + PAGE.min(size as usize));
        let part = s[pos..end].as_bytes();
        let piece = text(part.len() * stride as usize, |dst| {
            if escape {
                k::cs_failure_fragment(part, 0, dst)
            } else {
                k::cs_param_text(false, 0, part, dst)
            }
        })
        .unwrap();
        out.push_str(&piece);
        pos = end;
    }
}

pub fn string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    append(&mut out, s, false);
    out
}

// K emits the complete framing and selects which handles occur in it.
// Expand only the template, never search inside a substituted field.
fn expand(frame: &str, fields: &[(&str, &str)], escape: bool) -> String {
    let mut rest = frame;
    let mut out = String::new();
    while let Some((at, key, value)) = fields
        .iter()
        .filter_map(|&(key, value)| rest.find(key).map(|at| (at, key, value)))
        .min_by_key(|item| item.0)
    {
        out.push_str(&rest[..at]);
        append(&mut out, value, escape);
        rest = &rest[at + key.len()..];
    }
    out.push_str(rest);
    out
}

pub fn single(
    s: &str,
    escape: bool,
    write: impl FnOnce(&[u8]) -> Option<String>,
) -> Option<String> {
    if s.len() <= PAGE {
        return write(s.as_bytes());
    }
    let frame = write(FIELD.as_bytes())?;
    Some(expand(&frame, &[(FIELD, s)], escape))
}

pub fn derive(tool: &str, clause: &str) -> String {
    let write = |t: &str, c: &str| {
        text(t.len() + c.len() + 6, |dst| {
            k::cs_tool_derive(t.as_bytes(), c.as_bytes(), dst)
        })
        .unwrap()
    };
    if tool.len().max(clause.len()) <= PAGE {
        return write(tool, clause);
    }
    expand(
        &write(FIELD, OTHER),
        &[(FIELD, tool), (OTHER, clause)],
        false,
    )
}

pub fn form(name: &str, first: Option<&str>, count: usize) -> String {
    let write = |n: &str, f: &str| {
        text(128 + 2 * n.len() + f.len(), |dst| {
            k::cs_method_form(
                n.as_bytes(),
                count.try_into().unwrap_or(u32::MAX),
                first.is_some(),
                f.as_bytes(),
                dst,
            )
        })
        .unwrap()
    };
    let recv = first.unwrap_or_default();
    if name.len().max(recv.len()) <= PAGE {
        return write(name, recv);
    }
    if name.len() > PAGE {
        return expand(&write(FIELD, OTHER), &[(FIELD, name), (OTHER, recv)], false);
    }
    // Preserve the actual short method name for K's vocabulary decision.
    let mut marker = OTHER.to_string();
    while name.contains(&marker) {
        marker = marker.repeat(2);
    }
    expand(&write(name, &marker), &[(&marker, recv)], false)
}

pub fn declared(name: &str, groups: &[&str]) -> String {
    let wide = name.len() > PAGE || groups.iter().map(|s| s.len()).sum::<usize>() > PAGE;
    let n = if wide { FIELD } else { name };
    let mut data = vec![];
    let ends = groups
        .iter()
        .map(|g| {
            data.extend(if wide { OTHER } else { *g }.as_bytes());
            u32::try_from(data.len()).unwrap()
        })
        .collect::<Vec<_>>();
    let frame = text(n.len() + data.len() + ends.len() + 2, |dst| {
        k::cs_anatomy_declared(n.as_bytes(), &data, &ends, dst)
    })
    .unwrap();
    if !wide {
        return frame;
    }
    let mut parts = frame.split(OTHER);
    let mut out = expand(parts.next().unwrap(), &[(FIELD, name)], false);
    for group in groups {
        append(&mut out, group, false);
        out.push_str(parts.next().unwrap());
    }
    assert!(parts.next().is_none());
    out
}
