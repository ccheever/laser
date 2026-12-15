impl Collections {
    fn check_windows(&self, file: &File) -> Result<(), TypeError> {
        let loan = window_input::Loan::new(self, file);
        let i = ask(k::ct_collections_windows, &loan.p, &loan.pool, "", "", "").0;
        if i == 0 {
            return Ok(());
        }
        let (name, at) = loan.each[i as usize - 1];
        Err(window_error(name, at))
    }
}
