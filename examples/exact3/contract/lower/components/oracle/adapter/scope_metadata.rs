
// Scratch-only accessors for metadata held privately by contract-types.
// The returned scope has no declaration frames.
impl Scope {
    /// Return the metadata for a lowered component before binding its frames.
    pub fn lower_metadata(c: &Component) -> Self {
        Self {
            component: Arc::from(c.name.as_str()),
            action_captures: calls::captures(c),
            paginated: pages::indices(c),
            ..Self::default()
        }
    }
}
impl Shapes {
    /// Is this occurrence a collection read requiring a placement check?
    pub fn lower_collection_read(&self, at: Span) -> bool {
        self.collections.as_ref().is_some_and(|v| v.reads.contains(&at))
    }
}
