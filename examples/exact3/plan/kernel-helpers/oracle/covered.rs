// Appended only to the reference copy of head.rs to expose its private mode.
pub fn covered<'a>(
    id: u32,
    node: impl Fn(u32) -> Option<exact_plan_kernel_helpers::head::HeadNode<'a>>,
    parent: impl Fn(u32) -> Option<u32>,
    block: impl Fn(u32) -> Option<bool>,
) -> bool {
    let local = |v| node(v).map(|(ty, p, kids)| (ty, p, Children::owned(kids.iter().collect())));
    inactive_with(id, true, &local, &parent, &block)
}
