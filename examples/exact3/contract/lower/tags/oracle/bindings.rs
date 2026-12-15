// Observe requests made by the original link_color body. These services
// record fixed/compiled code and the style row without constructing a Plan.
include!("implied.rs");
struct Scope(bool);
type BindingsRow = (u32, u32);
fn style_row(id: exact_kernel_style::StyleId, code: u32, written: bool) -> BindingsRow {
    (id as u32 | (u32::from(written) << 16), code)
}
impl Lowerer<'_> {
    fn fixed(&self, style: bool, word: &str) -> u32 {
        assert!(style && word == "LinkText");
        1
    }
    fn expr_code(&self, value: &Expr, scope: &Scope, _: u16) -> Result<u32, ()> {
        assert!(matches!(value, Expr::Ternary(..)));
        scope.0.then_some(2).ok_or(())
    }
}
