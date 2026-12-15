pub(super) fn definitions() -> String {
    crate::expr_k::write(|dst|crate::expr_k::web_dataset_definitions(dst).unwrap()).unwrap()
}
