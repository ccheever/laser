// Only used by the additional differential pass after stock integration.
#[cfg(test)]
pub(super) fn plain_svg(
    nodes: &[contract_syntax::Node],
    owners: &std::collections::BTreeSet<u32>,
) -> bool {
    hoist::graphics_plain(nodes, owners)
}
#[cfg(test)]
fn check_length_text(name: &str, text: &str, span: Span) -> Result<(), LowerError> {
    let mut dst = vec![0; name.len() + text.len() + 512];
    let n = cl_ffi::cl_svg_length_text(name.as_bytes(), text.as_bytes(), &mut dst).unwrap();
    if n == 0 {
        Ok(())
    } else {
        err(
            "lower-svg-length",
            std::str::from_utf8(&dst[..n as usize]).unwrap(),
            span,
        )
    }
}
#[cfg(test)]
impl Lowerer<'_> {
    fn check_animation_names(&self, tag: &str, value: &Expr) -> Result<(), LowerError> {
        let (names, d) = self.graphics_declarations();
        graphics_literals(0, tag, value, &names, &d)
    }
    fn check_timeline_rows(&self, value: &Expr) -> Result<(), LowerError> {
        let (names, d) = self.graphics_declarations();
        graphics_literals(1, "", value, &names, &d)
    }
}
#[cfg(test)]
fn exit_ends(value: &Expr) -> Result<(), LowerError> {
    graphics_literals(2, "", value, "", &[])
}
