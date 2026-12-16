use super::dr_view::View;
use crate::{LowerError, cx::LowerCx, dr_ffi as k};
use contract_syntax::{Attr, Node, StyleDecl};

fn grow(size: usize) -> usize {
    let n = u32::try_from(size).expect("control output exceeds ABI limit");
    let next = n.saturating_mul(2);
    assert!(next > n, "control output exceeds ABI limit");
    next as usize
}

pub(crate) struct Rows<'a>(Vec<&'a Attr>);
impl<'a> Rows<'a> {
    pub(crate) fn all(&self) -> impl Iterator<Item = &'a Attr> + '_ {
        self.0.iter().copied()
    }
    pub(crate) fn of(attrs: &'a [Attr], styles: &'a [StyleDecl]) -> Self {
        let mut v = View::default();
        let [lo, hi] = v.attributes(attrs);
        if k::cl_control_roles_needs_styles(v.text.as_bytes(), &v.attrs).unwrap() {
            v.styles(styles);
        }
        let mut ids = vec![0; v.refs.len() + 1];
        loop {
            let n = k::cl_control_roles_all(
                v.text.as_bytes(),
                &v.attrs,
                &v.expr,
                &v.classes,
                lo,
                hi,
                &mut ids,
            )
            .unwrap();
            if n == u32::MAX {
                ids.resize(grow(ids.len()), 0);
                continue;
            }
            assert_ne!(n, u32::MAX - 1, "invalid control attribute projection");
            return Self(
                ids[..n as usize]
                    .iter()
                    .map(|&i| v.refs[i as usize])
                    .collect(),
            );
        }
    }
}
pub(crate) fn note_accent(cx: &mut LowerCx, ink: Option<(f64, bool)>) {
    let mut dst = [0; 3];
    let (ratio, dark) = ink.unwrap_or_default();
    assert!(
        k::cl_control_roles_note_accent(ink.is_some(), ratio.to_bits(), dark, &mut dst).unwrap()
    );
    cx.accent_ink = (dst[0] != 0).then_some((f64::from_bits(dst[1]), dst[2] != 0));
}

pub(crate) fn unreachable(
    cx: &LowerCx,
    view: &[Node],
    styles: &[StyleDecl],
    out: &mut Vec<LowerError>,
) {
    let mut v = View::new(styles);
    v.pack(cx, view);
    let mut rows = vec![0; 96];
    let mut bytes = vec![0; 1024];
    let (ratio, dark) = cx.accent_ink.unwrap_or((3.0, false));
    loop {
        let n = k::cl_control_roles(
            v.text.as_bytes(),
            &v.attrs,
            &v.expr,
            &v.classes,
            &v.nodes,
            &v.targets,
            &v.roles,
            ratio,
            dark,
            &mut rows,
            &mut bytes,
        )
        .unwrap();
        if n == u32::MAX {
            let max = u32::MAX as usize;
            assert!(
                bytes.len() < max || rows.len() < max,
                "control output exceeds ABI limit"
            );
            if bytes.len() < max {
                bytes.resize(grow(bytes.len()), 0);
            }
            if rows.len() < max {
                rows.resize(grow(rows.len()), 0);
            }
            continue;
        }
        assert_ne!(n, u32::MAX - 1, "invalid control view");
        let mut start = 0;
        for r in rows[..n as usize * 3].chunks_exact(3) {
            let end = r[2] as usize;
            out.push(LowerError {
                id: match r[0] {
                    1 => "forma-contrast",
                    2 => "forma-unreachable",
                    _ => unreachable!(),
                },
                span: v.spans[r[1] as usize],
                message: String::from_utf8(bytes[start..end].to_vec()).unwrap(),
            });
            start = end;
        }
        break;
    }
}
