impl Collections {
    fn lookup(&self, mode: u32, at: Span, name: &str, field: &str) -> (u32, lookup_input::Loan) {
        let loan = lookup_input::Loan::new(self, mode, at);
        let code = ask(
            k::ct_collections_lookup,
            &loan.data,
            &loan.pool,
            name,
            field,
            "",
        )
        .0;
        (code, loan)
    }
    pub(super) fn collection(&self, name: &str, span: Span) -> Option<&CollectionDecl> {
        let i = self.lookup(0, span, name, "").0;
        i.checked_sub(1).map(|j| &self.declarations[j as usize])
    }
    pub(super) fn status(&self, name: &str, span: Span) -> Option<StatusRef> {
        let (i, loan) = self.lookup(1, span, name, "");
        let at = loan.sites[(i / 2).checked_sub(1)? as usize];
        Some(if i % 2 == 0 {
            StatusRef::Collection(at)
        } else {
            StatusRef::Write(at)
        })
    }
    pub(super) fn foreign_result(&self, component: &str, name: &str, span: Span) -> bool {
        self.lookup(2, span, name, component).0 == 1
    }
}
impl Shapes {
    /// Whether this write can bind its generated ID.
    pub fn named_origin_add(&self, site: Span) -> bool {
        self.collections
            .as_deref()
            .unwrap_or(&Collections::default())
            .lookup(3, site, "", "")
            .0
            == 1
    }
    /// Resolve a write ID reference in the authoring component.
    pub fn write_id_site(&self, expr: &Expr) -> Option<Span> {
        let (mode, at, name, field) = lookup_input::member(expr);
        let (i, loan) = self
            .collections
            .as_deref()
            .unwrap_or(&Collections::default())
            .lookup(mode, at, name, field);
        Some(loan.sites[i.checked_sub(1)? as usize])
    }
}
