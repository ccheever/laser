        // The borrowed object is a one-geometry namespace. Its local
        // indices never leave this Reaches or authorize renderer access.
        let id = k::RcGeometryId::default();
        let geometry = k::RcGeometry { elements, ..Default::default() };
        let grant = k::rc_assets_lookup(&self.table, &self.inline, &mut self.tree,
            &mut self.nodes, &geometry, id, first, count).unwrap();
        match grant {
            0 => return self.tree.old,
            1 => (),
            u32::MAX => panic!("invalid geometry range"),
            words => self.nodes.resize(words as usize, 0),
        }
        let pair = fill();
        assert!(k::rc_assets_fill(&mut self.table, &mut self.inline, &mut self.tree,
            &mut self.nodes, &geometry, id, first, count, pair, false).unwrap());
        pair
    }
}
