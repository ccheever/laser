use crate::{image_k as k, plan::Plan};
use exact_plan::NodesId;

pub(crate) fn decode(bytes: &[u8]) -> Option<(u32, u32)> {
    crate::image_call("decode");
    let pair = k::web_img_dims_decode(bytes).unwrap();
    assert_ne!(pair, u64::MAX, "invalid character boundary in SVG");
    (pair != 0).then_some(((pair >> 32) as u32, pair as u32))
}

fn render(plan: &Plan, site: usize, tag: &str, mode: u32) -> String {
    let bindings = plan.node(NodesId(site as u32)).bindings;
    let mut rows = Vec::new();
    for bid in bindings.iter() {
        let b = plan.binding(bid);
        rows.extend([
            b.kind as u32,
            b.id as u32,
            exact_plan::bytecode::is_literal(plan, plan.code(b.expr)) as u32,
        ]);
    }
    let slot = k::web_img_dims_binding(
        tag.as_bytes(),
        &rows,
        plan.facts.asset_dims.len().try_into().unwrap(),
    )
    .unwrap();
    crate::image_call("policy");
    if slot == 0 {
        return String::new();
    }
    let b = plan.binding(bindings.iter().nth(slot as usize - 1).unwrap());
    let Ok(crate::lowering::Body {
        value: crate::lowering::Expr::Text(source),
        ..
    }) = crate::lowering::lower(plan, b.expr)
    else {
        return String::new();
    };
    let name = crate::image_name(&source);
    let (w, h) = plan.facts.asset_dims.get(name).copied().unwrap_or_default();
    let dims = (u64::from(w) << 32) | u64::from(h);
    let mut buf = [0; 64];
    let n = k::web_img_dims_write(mode, dims, &rows, &mut buf).unwrap();
    std::str::from_utf8(&buf[..n as usize]).unwrap().into()
}

// Return the existing static string by exact byte equality, with no leaks.
pub(crate) fn auto_css(plan: &Plan, site: usize, tag: &str) -> &'static str {
    let css = render(plan, site, tag, 0);
    ["", "width:auto;", "height:auto;", "width:auto;height:auto;"]
        .into_iter()
        .find(|s| *s == css)
        .unwrap()
}
pub(crate) fn html_attrs(plan: &Plan, site: usize, tag: &str) -> String {
    render(plan, site, tag, 1)
}
pub(crate) fn js_attrs(plan: &Plan, site: usize, tag: &str) -> String {
    render(plan, site, tag, 2)
}
