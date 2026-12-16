use crate::LowerError;
use asset_ffi as k;
use contract_syntax::{File, Node, Span};
use std::path::Path;
#[cfg(test)]
fn is_outside(s: &str) -> bool {
    k::cl_bundled_outside(s.as_bytes()).unwrap() != 0
}

pub(crate) fn asset_text(bytes: &[u8]) -> Result<&str, String> {
    let mut offset = 0;
    let mut serial = 0;
    while offset < bytes.len() {
        let page = &bytes[offset..bytes.len().min(offset.saturating_add(16384))];
        let used = k::cl_assets_text_page(page, bytes.len() as u64, offset as u64, serial).unwrap();
        if used == u32::MAX {
            let mut buf = [0; 80];
            let n = k::cl_assets_utf8(page, offset as u64, &mut buf).unwrap();
            return Err(std::str::from_utf8(&buf[..n as usize]).unwrap().to_owned());
        }
        assert!(used > 0 && used as usize <= page.len());
        offset += used as usize;
        serial += 1;
    }
    Ok(std::str::from_utf8(&bytes[..offset]).expect("K validated the file"))
}

fn sources(view: &[Node]) -> (String, Vec<u32>, Vec<Span>) {
    use crate::asset_document::{Document, NONE};
    let mut d = Document::default();
    let empty = d.list(&[]);
    let site = d.span(Span::default());
    let mut todo: Vec<_> = view.iter().rev().map(|n| (n, None)).collect();
    let mut roots = vec![];
    let mut owners = vec![];
    while let Some((n, base)) = todo.pop() {
        let Some(base) = base else {
            todo.push((n, Some(roots.len())));
            let children: Vec<_> = n.child_lists().flatten().collect();
            todo.extend(children.into_iter().rev().map(|child| (child, None)));
            continue;
        };
        let kids = d.list(&roots[base..]);
        roots.truncate(base);
        let id = if let Node::Element {
            tag,
            positional,
            attrs,
            span,
            instance,
            ..
        } = n
        {
            let tag = d.bytes(tag);
            let pos: Vec<_> = positional.iter().map(|e| d.expr(e, &mut owners)).collect();
            let pos = d.list(&pos);
            let attrs: Vec<_> = attrs
                .iter()
                .map(|a| {
                    let key = d.bytes(&a.name);
                    let expr = d.expr(&a.value, &mut owners);
                    let span = d.span(a.span);
                    d.row(55, 0, &[key, expr, span, u32::from(a.written)])
                })
                .collect();
            let attrs = d.list(&attrs);
            let location = d.span(*span);
            d.row(54, 0, &[tag, pos, attrs, kids, location, *instance])
        } else {
            // For structural wrappers only their ordered child lists are observed.
            d.row(54, 10, &[empty, kids, site])
        };
        roots.push(id);
    }
    let mut component = [empty; 21];
    component[0] = d.bytes("");
    component[4] = 0;
    component[16] = d.list(&roots);
    component[17] = d.row(141, 0, &[NONE, NONE, NONE, empty]);
    component[18] = d.row(13, 0, &[empty, empty]);
    component[19] = d.row(134, 0, &[empty, empty, empty]);
    component[20] = site;
    let owner = d.row(39, 0, &component);
    d.file(26, &[owner]);
    let mut rows = vec![0; owners.len() * 5];
    let mut text = vec![0; d.text.len()];
    let n = k::cl_assets_sources(
        &d.rows, &d.cells, &d.ranges, &d.kinds, &d.edges, &d.text, &mut text, &mut rows,
    )
    .unwrap();
    let mut visits = vec![];
    let mut positions = vec![];
    for row in rows[..n as usize * 5].chunks_exact(5) {
        let span = d.site(row[3], row[4]);
        visits.extend([
            row[0],
            row[1],
            row[2],
            span.line,
            span.col,
            span.end_col,
            span.source_id,
        ]);
        positions.push(span);
    }
    text.truncate(visits.last_chunk::<7>().map_or(0, |r| r[2] as usize));
    (String::from_utf8(text).unwrap(), visits, positions)
}

/// Literal SVG paths for watcher registration.
pub fn image_svg_paths(file: &File) -> Vec<String> {
    let (text, visits, _) = sources(&contract_syntax::inline(file).unwrap_or_default());
    let mut ranges = vec![0; 2 * (visits.len() / 7)];
    let capacity = ranges.len() * 2 + 2;
    let n = k::cl_image_svg_paths(
        text.as_bytes(),
        &visits,
        &mut ranges,
        &mut vec![0; capacity],
        &mut vec![0; capacity],
    )
    .unwrap();
    ranges[..n as usize * 2]
        .chunks_exact(2)
        .map(|r| text[r[0] as usize..(r[0] + r[1]) as usize].to_owned())
        .collect()
}

pub(crate) fn check(
    view: &[Node],
    root: &Path,
    native: bool,
) -> (Vec<LowerError>, Vec<LowerError>) {
    let (mut errors, mut warnings) = (vec![], vec![]);
    let (text, visits, positions) = sources(view);
    let mut slots = vec![0; 2 * positions.len() + 1];
    for (i, span) in positions.into_iter().enumerate() {
        let row = &visits[7 * i..];
        let s = &text[row[1] as usize..row[2] as usize];
        let mut dst = vec![0; 2 * s.len() + 384];
        let result = k::cl_assets_visit(
            text.as_bytes(),
            &visits,
            u32::try_from(i).expect("asset offset exceeds u32"),
            &mut dst,
            &mut slots,
        )
        .unwrap();
        let skip = u32::try_from(result >> 32).unwrap();
        if skip != u32::MAX {
            if let Ok(bytes) = crate::icons::ordinary(&root.join(&s[skip as usize..])) {
                if !k::cl_bundled_raster(&bytes[..bytes.len().min(12)]).unwrap() {
                    let parsed = asset_text(&bytes)
                        .and_then(|t| exact_svg_file::parse(t).map_err(|e| e.to_string()));
                    let mut emit = |detail: String, refused| {
                        let mut buf = vec![0; s.len() + detail.len() + 320];
                        let n = k::cl_bundled_check(
                            s.as_bytes(),
                            native,
                            refused,
                            detail.as_bytes(),
                            &mut buf,
                        )
                        .unwrap();
                        buf.truncate((n & 0x7fffffff) as usize);
                        let dest = if n >> 31 != 0 {
                            &mut errors
                        } else {
                            &mut warnings
                        };
                        dest.push(LowerError {
                            id: "lower-image-svg",
                            message: String::from_utf8(buf).unwrap(),
                            span,
                        });
                    };
                    match parsed {
                        Ok(doc) => {
                            for reason in doc.warnings {
                                emit(reason, false)
                            }
                        }
                        Err(e) => emit(e, true),
                    }
                }
            }
        }
        if u32::try_from(result & u64::from(u32::MAX)).unwrap() != 0 {
            dst.truncate(u32::try_from(result & u64::from(u32::MAX)).unwrap() as usize);
            errors.push(LowerError {
                id: "lower-asset-path",
                message: String::from_utf8(dst).unwrap(),
                span,
            });
        }
    }
    (errors, warnings)
}
