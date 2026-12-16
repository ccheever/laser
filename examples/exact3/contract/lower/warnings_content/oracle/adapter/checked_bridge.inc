
// Test overlay only. Lend private inputs to the same warning adapter used
// by the differential harness, without changing the checker or its results.
impl Shapes {
    /// Lend the checked collection read sites without resolving any name.
    pub fn wc_read_sites(&self) -> impl Iterator<Item = Span> + '_ {
        self.collections.iter().flat_map(|c| c.reads.iter().copied())
    }
}

impl Scope {
    /// Borrow the native component metadata needed by computed expressions.
    /// The caller supplies the complete declaration frame selected in K.
    pub fn wc_component(c: &Component, names: Vec<(String, Ref, Ty)>) -> Self {
        let mut scope = Self {
            component: Arc::from(c.name.as_str()),
            action_captures: calls::captures(c),
            paginated: pages::indices(c),
            ..Self::default()
        };
        scope.push(names);
        scope
    }
}
