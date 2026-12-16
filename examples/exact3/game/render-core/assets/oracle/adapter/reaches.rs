// K's game-data tree counts comparisons and moves on real lookups.
// Only the SortedVec control uses the ordered row implementation.
pub(crate) struct Reaches {
    tree: k::GDTree,
    nodes: Vec<u64>,
    #[cfg(debug_assertions)]
    sorted: Option<Vec<k::RcAssetsReach>>,
}

impl Default for Reaches {
    fn default() -> Self {
        Self {
            tree: k::rc_index_new().unwrap(),
            nodes: Vec::new(),
            #[cfg(debug_assertions)]
            sorted: None,
        }
    }
}

impl Reaches {
    #[cfg(debug_assertions)]
    pub fn comparisons(&self) -> u64 { self.tree.comparisons }
    #[cfg(debug_assertions)]
    pub fn moves(&self) -> u64 { self.tree.moves }
    #[cfg(debug_assertions)]
    pub fn set_fault(&mut self, fault: exact_game_core::data::IndexFault) {
        use exact_game_core::data::IndexFault;
        self.sorted = match fault {
            IndexFault::None => None,
            IndexFault::SortedVec => Some(Vec::new()),
            _ => panic!("unsupported reach fault"),
        };
    }

    fn clear(&mut self, status: u32) {
        let remaining = k::rc_assets_invalidate(self.tree.len, status).unwrap();
        assert!(remaining <= self.tree.len);
        if remaining == 0 {
            self.tree = k::rc_index_new().unwrap();
            self.nodes.clear();
            #[cfg(debug_assertions)]
            if let Some(rows) = &mut self.sorted { rows.clear(); }
        }
    }

    fn query(&mut self, elements: u32, first: u32, count: u32, fill: impl FnOnce() -> u64) -> u64 {
        #[cfg(debug_assertions)]
        if let Some(rows) = &mut self.sorted {
            let used = rows.len().try_into().unwrap();
            let at = k::rc_assets_cache(rows, used, elements, first, count, 0, false).unwrap();
            if at != used { return rows[at as usize].value; }
            let pair = fill();
            rows.push(k::RcAssetsReach::default());
            let placed = k::rc_assets_cache(rows, used, elements, first, count, pair, true).unwrap();
            self.tree.moves += u64::from(used - placed);
            return pair;
        }
        let key = k::gd_pack(3, first.into(), count.into()).unwrap();
        self.tree = k::gd_op(&self.tree, &mut self.nodes, &mut [], 2, key, 0).unwrap();
        if self.tree.found { return self.tree.old; }
        let pair = fill();
        let grant = k::rc_index_need(&self.tree).unwrap();
        assert_ne!(grant, u64::MAX);
        self.nodes.resize((grant >> 32) as usize, 0);
        self.tree = k::gd_op(&self.tree, &mut self.nodes, &mut [], 0, key, pair).unwrap();
        assert_eq!(self.tree.code, 0);
        pair
    }
}
