        let h=self.discretionary.find(self.start,end,p.flow.cells.len());
        let row=[self.x,self.origin,p.prefix[self.settled],h.as_ref().map_or(0.,|h|p.prefix[h.cell as usize]),p.prefix[fit_end],
                 edge_prefix.get(fit_end).copied().unwrap_or_default(),edge_prefix.get(end).copied().unwrap_or_default(),
                 removed_edge_prefix.get(fit_end).copied().unwrap_or_default(),removed_edge_prefix.get(end).copied().unwrap_or_default(),
                 h.as_ref().map_or(0.,|h|f64::from_bits(h.width_bits))];
        Some(engine_k::te_offer(&row,soft,h.is_some(),cfg!(target_arch="aarch64")).unwrap())
