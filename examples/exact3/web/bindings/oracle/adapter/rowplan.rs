// Opaque output loans for the sole WebRowPlanDeps row, its byte store
// and the slot list. The key aliases the first byte-store entry.
pub(crate) struct RowPlan([u32; 5], Vec<u8>, Vec<u64>);

impl RowPlan {
    pub(crate) fn new(
        site: usize,
        plan: &Plan,
        scope: &Scope,
        deps: Vec<String>,
        fast: Vec<usize>,
        development: bool,
    ) -> Self {
        let flags = row_flags(plan, scope, development, false);
        let outer = scope.enclosing_kept.as_deref().unwrap_or_default();
        let count = deps.len();
        let mut ends = Vec::new();
        let mut bytes = Vec::new();
        let env = scope
            .flat
            .then(|| crate::shapes::environment(plan, scope))
            .unwrap_or_default();
        for s in deps.into_iter().chain(env) {
            bytes.extend(s.as_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        let mut words = [0; 5];
        let slots = fast.into_iter().map(|v| v as u64).collect::<Vec<_>>();
        let mut dst = vec![0; bytes.len() + ends.len() + 2];
        let n = crate::web_k::web_bindings_plan_row(
            site.try_into().unwrap(),
            flags,
            count.try_into().unwrap(),
            outer.as_bytes(),
            &bytes,
            &ends,
            &slots,
            &mut words,
            &mut dst,
        )
        .unwrap();
        dst.truncate(n.try_into().unwrap());
        Self(words, dst, slots)
    }
}
