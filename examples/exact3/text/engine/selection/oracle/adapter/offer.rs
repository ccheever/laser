        let h=p.spaced_hyphen(self.start,end);
        let row=[self.x,self.origin,p.prefix[self.settled],h.map_or(0.,|h|p.prefix[h.cell]),p.prefix[fit_end],
                 edge_prefix.get(fit_end).copied().unwrap_or_default(),edge_prefix.get(end).copied().unwrap_or_default(),
                 removed_edge_prefix.get(fit_end).copied().unwrap_or_default(),removed_edge_prefix.get(end).copied().unwrap_or_default(),
                 h.map_or(0.,|h|h.width)];
        Some(engine_k::te_offer(&row,soft,h.is_some(),cfg!(target_arch="aarch64")).unwrap())
