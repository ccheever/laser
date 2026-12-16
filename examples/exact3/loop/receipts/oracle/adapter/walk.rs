// The unmodified table test lends its same literal to two APIs. Only the
// pinned Walk needs a BTreeMap. Forward every other query to it unchanged.
#[cfg(test)]
mod legacy {
    use super::*;
    use crate::receipt::NamedControls;
    pub(super) struct View<'a>(legacy_reference::Walk<'a>);
    #[allow(non_snake_case)]
    pub(super) fn Walk(units: &Units) -> View<'_> {
        View(legacy_reference::Walk(units))
    }
    impl<'a> std::ops::Deref for View<'a> {
        type Target = legacy_reference::Walk<'a>;
        fn deref(&self) -> &Self::Target { &self.0 }
    }
    impl View<'_> {
        pub(super) fn select(&self, paths: &BTreeSet<String>, controls: Option<&NamedControls>) -> Selection {
            let literal = controls.map(|c| c.fixture.clone().unwrap().into());
            self.0.select(paths, literal.as_ref())
        }
    }
}
