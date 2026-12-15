pub fn display_in_scope<const COMPONENTS: bool>(
    scope: &mut DisplayScope<'_>,
    node: &exact_plan::NodesRow,
    binding: &BindingsRow,
) -> bool {
    let result = reference_display_in_scope::<COMPONENTS>(scope, node, binding);
    let mut q = crate::display_bridge::Query::inputs(scope.plan, scope.order, COMPONENTS);
    let pc = q.expression(scope.plan, binding.expr);
    q.guard(node.arm, pc, 0);
    q.trace(10, result as u32);
    result
}
