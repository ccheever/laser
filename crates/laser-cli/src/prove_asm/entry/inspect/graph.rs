//! @ref LLP 0049.017.011#following-the-outer-call
//! Compare all named procedures in the same file, including relocations.
//! This produces inspection data, never a build or a proof of behavior.
use super::super::{image, locate, portable};
use super::{Result, Stage, blake3_hex, fs, io, is_valid_symbol_prefix, jstr, standalone};
use laser_pilot::region::entry::inspect::link::graph::{Procedure, check};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn report(file: &str, root: &str, leaves: &str, options: &[String]) -> Result<String> {
    if !file.ends_with(".lsrk") || file.starts_with('-') {
        return Err("expected K source".into());
    }
    let mut args = options.iter().map(String::as_str);
    let (mut prefix, mut path, mut json) = (None, None, false);
    let mut files = vec![];
    while let Some(flag) = args.next() {
        match flag {
            "--json" if !json => json = true,
            "--body" if files.len() < 64 => files.push(
                args.next()
                    .filter(|s| s.ends_with(".lsrm") && !s.starts_with('-'))
                    .ok_or("expected .lsrm path")?,
            ),
            "--symbol-prefix" if prefix.is_none() => {
                prefix = Some(args.next().ok_or("expected prefix")?)
            }
            "--require-linked-entries" if path.is_none() => {
                path = Some(args.next().ok_or("expected executable")?)
            }
            _ => return Err(format!("unexpected composition argument {flag}")),
        }
    }
    if !json || files.is_empty() {
        return Err("expected --body FILE.lsrm for each exported procedure and --json".into());
    }
    let prefix = prefix.unwrap_or("laser_");
    let (source, m) = standalone(file)?;
    let (graph, exports) = portable::with_exports(&m, root, leaves)?;
    let providers = leaves.split(',').collect::<Vec<_>>();
    let mut all = BTreeMap::new();
    for file in files {
        let stage = Stage::create(&std::env::temp_dir())?;
        let text = fs::read_to_string(file).map_err(io)?;
        let p = Procedure::parse(&text, &m, &providers, &stage.0)?;
        if !is_valid_symbol_prefix(&format!("_{prefix}{}", p.name)) || !exports.contains(&p.name) {
            return Err(format!(
                "expected an exported K procedure in this graph: {}",
                p.name
            ));
        }
        if all.insert(p.name.clone(), p).is_some() {
            return Err("duplicate machine procedure".into());
        }
    }
    let present: BTreeSet<_> = all.keys().cloned().collect();
    if let Some(name) = exports.difference(&present).next() {
        return Err(format!("missing machine procedure {name}"));
    }
    check(root, &all)?;
    let image = path.map(fs::read).transpose().map_err(io)?;
    let mut origins = BTreeMap::new();
    let mut ranges = Vec::new();
    let symbol = |name: &str| format!("_{prefix}{name}");
    let digest = if let Some(bytes) = &image {
        let symbols = image::symbols(bytes).ok_or("expected Darwin Arm64 executable")?;
        for (name, body) in &all {
            let len = 4 * body.words.len();
            let (start, i) = symbols
                .entry(&symbol(name), len)
                .ok_or_else(|| format!("expected unique linked {name}"))?;
            let end = start.checked_add(len as u64).ok_or("invalid code range")?;
            let j = i.checked_add(len).ok_or("invalid file range")?;
            if ranges
                .iter()
                .any(|&(a, b, x, y)| (a < end && start < b) || (x < j && i < y))
            {
                return Err(format!("overlapping linked procedure {name}"));
            }
            ranges.push((start, end, i, j));
            origins.insert(name.clone(), start);
        }
        jstr(&blake3_hex(bytes))
    } else {
        "null".into()
    };
    let mut listing = Vec::new();
    for (name, p) in &all {
        let sym = symbol(name);
        let (words, address, offset) = if let Some(bytes) = &image {
            let words = p.resolve(origins[name], &origins)?;
            let at = locate(bytes, &words, p.align, &sym)?;
            (words, at.addr.to_string(), at.start.to_string())
        } else {
            (p.words.clone(), "null".into(), "null".into())
        };
        let calls = p
            .edges
            .iter()
            .map(|e| {
                format!(
                    r#"{{"index":{},"link":{},"target":{}}}"#,
                    e.index,
                    e.link,
                    jstr(&symbol(&e.target))
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        listing.push(format!(r#"{{"symbol":{},"alignment":{},"address":{address},"file_offset":{offset},"words":{words:?},"calls":[{calls}]}}"#,jstr(&sym),p.align));
    }
    Ok(format!(
        r#"{{"proved":false,"selectable":false,"source_blake3":"{}","graph_blake3":"{}","image_blake3":{digest},"root":{},"procedures":[{}]}}"#,
        blake3_hex(source.as_bytes()),
        blake3_hex(graph.as_bytes()),
        jstr(&symbol(root)),
        listing.join(",")
    ))
}
