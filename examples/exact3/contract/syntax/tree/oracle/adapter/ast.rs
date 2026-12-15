use crate::tree_view::View;
use crate::*;
pub fn fields(s: Span) -> [u32; 5] {
    [
        s.line,
        s.col,
        s.end_col,
        s.source_id,
        s.expression.map_or(0, |n| n.get()),
    ]
}
pub fn span(d: [u32; 5]) -> Span {
    Span {
        line: d[0],
        col: d[1],
        end_col: d[2],
        source_id: d[3],
        expression: std::num::NonZeroU32::new(d[4]),
    }
}
pub fn names<'a>(it: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut data = vec![];
    let ends = it
        .map(|s| {
            data.extend(s.as_bytes());
            data.len().try_into().unwrap()
        })
        .collect();
    (data, ends)
}
pub fn message(
    name: &str,
    it: impl Iterator<Item = impl AsRef<str>>,
    props: Option<usize>,
) -> String {
    let mut data = vec![];
    let ends = it
        .map(|s| {
            data.extend(s.as_ref().as_bytes());
            data.len().try_into().unwrap()
        })
        .collect::<Vec<_>>();
    let mut dst = vec![0; name.len() + data.len() + ends.len() * 4 + 64];
    let n = if let Some(p) = props {
        tree_ffi::cs_component_missing_props_message(
            name.as_bytes(),
            &data,
            &ends,
            u32::try_from(p).unwrap(),
            &mut dst,
        )
    } else {
        tree_ffi::cs_file_unknown_component_message(name.as_bytes(), &data, &ends, &mut dst)
    }
    .unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
include!("tree_projection.rs");
pub fn effects(action: &Action) -> Vec<Effect<'_>> {
    let mut v = View::default();
    let mut refs = vec![];
    let root = statements(&mut v, &mut refs, &action.body);
    let mut dst = vec![0; 3 * refs.len()];
    let mut stack = vec![0; 3 * (1 + 2 * refs.len())];
    let n = tree_ffi::cs_action_effects(
        root, &v.rows, &v.cells, &v.ranges, &v.edges, &mut stack, &mut dst,
    )
    .unwrap();
    dst[..3 * n as usize]
        .chunks_exact(3)
        .map(|row| {
            let (target, span) = match refs[row[0] as usize].unwrap() {
                Stmt::Assign { target, span, .. } | Stmt::Send { target, span, .. } => {
                    (target, *span)
                }
                _ => unreachable!(),
            };
            let call = refs.get(row[1] as usize).map(|s| {
                let Stmt::Call { action, span, .. } = s.unwrap() else {
                    unreachable!()
                };
                (action.as_str(), *span)
            });
            Effect {
                target,
                span,
                send: row[2] != 0,
                call,
            }
        })
        .collect()
}
