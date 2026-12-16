impl Compiled<'_> {
    fn reads_style_name(&self, text: &str, row: exact_kernel_style::StyleId) -> bool {
        k::ses_edit_reads_style(text.as_bytes(), &edit_theme(self.plan), row.bit()).unwrap()
    }
}
