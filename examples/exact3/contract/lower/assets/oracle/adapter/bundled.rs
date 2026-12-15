use crate::LowerError;
use asset_ffi as k;
use contract_syntax::{Expr, File, Node, Span};
use std::path::Path;
#[cfg(test)]
fn is_outside(s: &str) -> bool {
    k::cl_bundled_outside(s.as_bytes()).unwrap() != 0
}

pub(crate) fn asset_text(bytes: &[u8]) -> Result<&str, String> {
    let mut buf = [0; 64];
    let n = k::cl_assets_utf8(bytes, &mut buf).unwrap();
    if n != 0 {
        return Err(std::str::from_utf8(&buf[..n as usize]).unwrap().to_owned());
    }
    Ok(std::str::from_utf8(bytes).expect("K validated the file"))
}

enum Row<'a> {
    View(&'a [Node]),
    Node(&'a Node),
    Slot(Option<&'a str>, &'a Expr),
    Expr(&'a Expr),
}
fn sources(view: &[Node]) -> (String, Vec<u32>, Vec<Span>) {
    let mut queue = vec![Row::View(view)];
    let (mut nodes, mut edges, mut spans, mut text) = (vec![], vec![], vec![], String::new());
    let mut i = 0;
    while i < queue.len() {
        let at = queue.len();
        let mut span = Span::default();
        let tag = match queue[i] {
            Row::View(list) => {
                queue.extend(list.iter().map(Row::Node));
                0
            }
            Row::Node(Node::Element {
                tag,
                positional,
                attrs,
                children,
                ..
            }) => {
                text.push_str(tag);
                queue.extend(positional.iter().map(|x| Row::Slot(None, x)));
                queue.extend(attrs.iter().map(|a| Row::Slot(Some(&a.name), &a.value)));
                queue.extend(children.iter().map(Row::Node));
                8
            }
            Row::Node(n) => {
                queue.extend(n.child_lists().flatten().map(Row::Node));
                0
            }
            Row::Slot(key, x) => {
                queue.push(Row::Expr(x));
                if let Some(k) = key {
                    text.push_str(k);
                    2
                } else {
                    1
                }
            }
            Row::Expr(e) => match e {
                Expr::Str(s, p) => {
                    span = *p;
                    text.push_str(s);
                    3
                }
                Expr::Template(parts, p) => {
                    if let Some(s) = crate::symbols::constant(parts) {
                        span = *p;
                        text.push_str(&s);
                        4
                    } else {
                        7
                    }
                }
                Expr::Ternary(_, a, b, _) => {
                    queue.extend([Row::Expr(a), Row::Expr(b)]);
                    5
                }
                Expr::Let { body, .. } => {
                    queue.push(Row::Expr(body));
                    6
                }
                _ => 7,
            },
        };
        spans.push(span);
        nodes.extend([
            tag,
            u32::try_from(edges.len()).expect("asset offset exceeds u32"),
            u32::try_from(queue.len() - at).unwrap(),
            u32::try_from(text.len()).expect("asset offset exceeds u32"),
        ]);
        edges.extend(
            u32::try_from(at).expect("asset offset exceeds u32")
                ..u32::try_from(queue.len()).expect("asset offset exceeds u32"),
        );
        i += 1;
    }
    let mut rows = vec![0; 2 * i];
    let n = k::cl_assets_sources(
        text.as_bytes(),
        &nodes,
        &edges,
        &mut vec![0; 2 * i],
        &mut rows,
    )
    .unwrap();
    let mut visits = vec![];
    let mut positions = vec![];
    for r in rows[..n as usize].chunks_exact(2) {
        let index = r[0] as usize;
        let s = spans[index];
        visits.extend([
            r[1],
            nodes[4 * index - 1],
            nodes[4 * index + 3],
            s.line,
            s.col,
            s.end_col,
            s.source_id,
        ]);
        positions.push(s);
    }
    (text, visits, positions)
}

/// Literal SVG paths for watcher registration.
pub fn image_svg_paths(file: &File) -> Vec<String> {
    let (text, visits, _) = sources(&contract_syntax::inline(file).unwrap_or_default());
    let mut data = String::new();
    let mut ends = vec![];
    for row in visits.chunks_exact(7).filter(|r| r[0] == 1) {
        data.push_str(&text[row[1] as usize..row[2] as usize]);
        ends.push(u32::try_from(data.len()).expect("asset offset exceeds u32"));
    }
    let mut ranges = vec![0; 2 * ends.len()];
    let n = k::cl_image_svg_paths(data.as_bytes(), &ends, &mut ranges).unwrap();
    ranges[..n as usize * 2]
        .chunks_exact(2)
        .map(|r| data[r[0] as usize..(r[0] + r[1]) as usize].to_owned())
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
            if let Ok(bytes) = std::fs::read(root.join(&s[skip as usize..])) {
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
