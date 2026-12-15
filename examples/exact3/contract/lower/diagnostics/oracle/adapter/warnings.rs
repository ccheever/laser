pub(crate) use text_styles::{TextStyle, TextStyles};
/// Every warning earned by the checked file.
pub fn warnings(checked: &Checked<'_>) -> Vec<LowerError> {
    schedule::run(
        20,
        &crate::cx::LowerCx::default(),
        checked,
        &TextStyles::new(),
        vec![],
    )
}
pub(crate) fn with_text_styles(
    cx: &crate::cx::LowerCx,
    checked: &Checked<'_>,
    lowered: &TextStyles,
    out: Vec<LowerError>,
) -> Vec<LowerError> {
    schedule::run(21, cx, checked, lowered, out)
}
pub(crate) fn refusals_view(view: &[Node]) -> Vec<LowerError> {
    schedule::refusal(view)
}
use warn_rows::clock as performance_now;
fn metadata(node: &Node) -> bool {
    schedule::skip(std::slice::from_ref(node)) != 0
}
