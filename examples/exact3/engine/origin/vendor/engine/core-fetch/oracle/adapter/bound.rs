use super::*;
use exact_core::CoreFault;
type Got = Option<Value>;
#[derive(Clone, Copy, Default)]
pub(crate) struct Converted;
#[derive(Clone, Copy, Default)]
pub(crate) struct Spelled;
#[derive(Clone, Copy, Default)]
pub(crate) struct Checked;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Limit {
    Aggregate,
    List(std::num::NonZeroU32),
}
pub(crate) struct Page<'a> {
    pub plan: &'a Plan,
    pub ty: TypesId,
    pub left: &'a std::cell::Cell<Result<(u64, usize), Limit>>,
}
// Private policy interface for the test-supplied seeded implementations.
// Ask the actual test policy which paths scan and which convert.
// Production policies select their K operation directly.
pub(crate) struct Reader<'a, P> {
    lexeme: String,
    converted: bool,
    marker: std::marker::PhantomData<&'a P>,
}
impl<P> Reader<'_, P> {
    fn number(&mut self) -> Result<f64, CoreFault> {
        self.converted = true;
        Ok(-0.0)
    }
}
macro_rules! lexeme {
    ($reader:ident) => {
        $reader.lexeme = "-0".into();
    };
}
pub(crate) trait Numbers: Copy {
    type Errors;
    const MODE: Option<u32> = None;
    fn number(r: &mut Reader<'_, Self>, _: &Shape) -> Result<Got, CoreFault> {
        r.number().map(|n| Some(Value::Number(n)))
    }
    fn ignored(r: &mut Reader<'_, Self>) -> Result<(), CoreFault> {
        r.number().map(drop)
    }
}
impl Numbers for Converted {
    type Errors = Converted;
    const MODE: Option<u32> = Some(0);
}
impl Numbers for Spelled {
    type Errors = Checked;
    const MODE: Option<u32> = Some(1);
}
impl Numbers for Checked {
    type Errors = Checked;
    const MODE: Option<u32> = Some(2);
}
pub(crate) fn policy<P: Numbers>() -> u32 {
    if let Some(flag) = P::MODE {
        return k::fetch_policy(flag).unwrap();
    }
    let mut reader = Reader::<P> {
        lexeme: String::new(),
        converted: false,
        marker: std::marker::PhantomData,
    };
    let selection = P::number(&mut reader, &Shape::Number).unwrap().unwrap();
    if reader.converted {
        assert_eq!(selection.as_str(), Some("0"));
        return k::fetch_policy(3).unwrap();
    }
    assert_eq!(selection.as_str(), Some("-0"));
    P::ignored(&mut reader).unwrap();
    if !reader.converted {
        return k::fetch_policy(4).unwrap();
    }
    assert_eq!(
        std::any::type_name::<P::Errors>(),
        std::any::type_name::<Converted>()
    );
    k::fetch_policy(5).unwrap()
}
fn select_mapped(
    s: &[u8],
    sel: &Selection,
    paths: &[String],
) -> (Option<Result<Value, MappedFieldFailure>>, Counts) {
    let a = trace(s, sel, 3, paths, None);
    (
        a.result().map(Ok).or_else(|| a.mismatch().map(Err)),
        a.counts(),
    )
}
#[cfg(debug_assertions)]
mod tests;
