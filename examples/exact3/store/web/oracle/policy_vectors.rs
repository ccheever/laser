pub(crate) fn routes<F: FileLayer + FileInventory, L>(
    store: &WebStore<F, L>,
    owed: bool,
) -> (Option<Job>, Option<Job>) {
    store.routed(owed)
}
