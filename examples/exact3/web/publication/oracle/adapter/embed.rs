use crate::{build_for, build_record, census, diagnostic::usage, drawing, plan::Plan,
    projection::Page, route_embed::EmbedBuild, Build, ColdEntries};
use exact_op::Envelope;

pub fn valid_custom_element_tag(tag: &str) -> bool {
    publication::web_valid_custom_element_tag(tag.as_bytes()).unwrap()
}

fn render(mut f: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut buf = vec![0u8; 8192];
    loop {
        let n=f(&mut buf);
        if n!=-1 {
            buf.truncate(usize::try_from(n).expect("invalid publication input"));
            return String::from_utf8(buf).unwrap();
        }
        let cap=buf.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(cap>buf.len());
        buf.resize(cap,0);
    }
}

pub(crate) fn fragment_document(root: &str, scheme: Option<&str>, mode_css: &str,
    layout_css: &str, page_html: &str) -> String {
    render(|dst| publication::web_fragment_document(root.as_bytes(),
        scheme.unwrap_or_default().as_bytes(),scheme.is_some(),mode_css.as_bytes(),
        layout_css.as_bytes(),page_html.as_bytes(),dst).unwrap())
}

pub(crate) fn bundle_module(plan: &Plan, page: &Page, root_css: &str, embed: &EmbedBuild,
    app_id: Option<&str>) -> String {
    let hash=crate::route_window::app_id_hash(plan,app_id);
    render(|dst| publication::web_bundle_module(page.html.as_bytes(),page.shape_data.as_bytes(),
        page.activation.as_bytes(),root_css.as_bytes(),hash.as_bytes(),
        embed.custom_element.as_deref().unwrap_or_default().as_bytes(),
        embed.history as u32,plan.router.is_some(),page.press_haptic,dst).unwrap())
}
