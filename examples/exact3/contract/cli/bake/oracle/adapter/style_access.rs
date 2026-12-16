// Read-only accessors installed only in the throwaway kernel copy.
// The provider lends the document, ordered starts and bare text style.
// No parent walk or computed_source call in these getters.
impl<'a> StyleNodeRef<'a> {
    pub fn bake_document(&self) -> &StyleProps {
        &self.tree.document_style
    }
    pub fn bake_starts(&self) -> [Option<&StyleProps>; 2] {
        [StyleId::Direction, StyleId::FontSize]
            .map(|id| self.tree.style_starts(self.idx).find(|s| s.mask.has(id)))
    }
    pub fn bake_bare(&self) -> Option<&StyleProps> {
        self.tree.text_style_start(self.idx, false)
    }
}
