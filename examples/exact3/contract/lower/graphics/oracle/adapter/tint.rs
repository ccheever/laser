use super::*;
use crate::LowerError;

pub(crate) fn tints(nodes: &[Node], file: &File, lowered: &TextStyles, out: &mut Vec<LowerError>) {
    let mut g = Projection::default();
    g.inputs(nodes, file, lowered);
    let mut scratch = vec![0; 3 * g.nodes.len() / 10];
    let mut dst = vec![0; scratch.len()];
    let mut messages = vec![0; g.text.len() + 512];
    let n = loop {
        let count = cl_ffi::cl_symbols_tint(
            g.text.as_bytes(),
            &g.e,
            &g.rows,
            &g.nodes,
            &g.styles,
            &g.made,
            &mut scratch,
            &mut dst,
            &mut messages,
        )
        .unwrap();
        if count != u32::MAX {
            break count as usize;
        }
        assert!(messages.len() <= (g.text.len() + 512) * (1 + g.nodes.len() / 10));
        messages.resize({ let n = messages.len(); assert!(n < u32::MAX as usize, "graphics buffer at the u32 limit"); n.saturating_mul(2).max(1).min(u32::MAX as usize) }, 0);
    };
    if n == 0 {
        return;
    }
    let params = crate::params::Shown::local(&crate::params::tokens(file));
    for row in dst[..3 * n].chunks_exact(3) {
        let message = std::str::from_utf8(&messages[row[1] as usize..row[2] as usize]).unwrap();
        out.push(LowerError {
            id: "lower-symbol-tint",
            message: params.text(message),
            span: g.attrs[row[0] as usize].span,
        });
    }
}
