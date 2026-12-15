pub(crate) fn probe_conflict(a: &Ty, b: &Ty) -> bool {
    different_scalar_kinds(a, b)
}
