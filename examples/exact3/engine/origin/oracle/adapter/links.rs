    fn mask(self) -> u32 {
        [self.decode_mapped.is_some(), self.window.is_some(), self.ranked.is_some(),
         self.projected.is_some(), self.paging.is_some(), self.projected.is_some_and(|p|p.capture.is_some()),
         self.paging.is_some_and(|p|p.mapped)].iter().enumerate()
            .map(|(i,b)| u32::from(*b)<<i).sum()
    }

    fn from_mask(bits:u32) -> Self {
        if bits==40 { return Self::NOTEBOOK }
        let mut result=Self::FLAT;
        if bits&1!=0 { result=result.with_mapped_fields() }
        if bits&2!=0 { result=result.with_composite_window() }
        if bits&4!=0 { result=result.with_served_order() }
        if bits&8!=0 { result=result.with_projected_order() }
        if bits&16!=0 { result=result.with_paging() }
        result
    }
