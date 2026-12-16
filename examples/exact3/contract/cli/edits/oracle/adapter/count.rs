    pub fn error_count(&self) -> usize {
        let flags:Vec<_>=self.diagnostics.iter().map(|d|u8::from(d.error.is_warning())).collect();
        usize::try_from(cli_k::replacements::cli_check_report_error_count(&flags).unwrap()).unwrap()
    }
