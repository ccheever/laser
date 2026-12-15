pub(crate) fn probe_conflict(a: &Ty, b: &Ty) -> bool {
    different_scalar_kinds(a, b)
}
pub(crate) fn probe_contains(t: &Ty) -> bool {
    contains_action(t)
}
pub(crate) fn probe_args(
    name: &str,
    args: &[Expr],
    sc: &Scope,
    sh: &Shapes,
) -> Result<(), TypeError> {
    action_arg(name, args, sc, sh)
}
