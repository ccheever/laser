// Access to the original private fields for differential capture only.
impl BoxGeometry {
    pub(crate) fn from_wire(s: &crate::geometry::BoxGeometry) -> Self {
        Self {
            writing: s.writing,
            padding: s.padding,
            border: s.border,
            start: s.start,
            edges: s.edges,
            basis: s.basis,
            definite_block: s.definite_block,
            ratio_minimum: s.ratio_minimum,
            ratio: s.ratio,
            ignore_own_size: s.ignore_own_size,
            ratio_edges: s.ratio_edges,
            limits: s.limits,
            available: s.available,
            env: s.env,
            align: s.align,
        }
    }
    pub(crate) fn to_wire(self) -> crate::geometry::BoxGeometry {
        crate::geometry::BoxGeometry {
            writing: self.writing,
            padding: self.padding,
            border: self.border,
            start: self.start,
            edges: self.edges,
            basis: self.basis,
            definite_block: self.definite_block,
            ratio_minimum: self.ratio_minimum,
            ratio: self.ratio,
            ignore_own_size: self.ignore_own_size,
            ratio_edges: self.ratio_edges,
            limits: self.limits,
            available: self.available,
            env: self.env,
            align: self.align,
        }
    }
}
