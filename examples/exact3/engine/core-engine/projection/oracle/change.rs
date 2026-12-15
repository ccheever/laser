    fn ordered_items(&self) -> Vec<&Item> {
        let items=self.original_ordered_items();
        if let Ok(path)=std::env::var("CE_CHANGE") {
            use std::io::Write as _;
            let mut f=std::fs::OpenOptions::new().append(true).open(path).unwrap();
            let held=self.held.iter().flat_map(|&(a,b,j,o)|[a,b,j,o]).collect::<Vec<_>>();
            let updates=self.items.iter().map(|(i,_)|*i).collect::<Vec<_>>();
            let starts=self.splices.iter().map(|s|s.at).collect::<Vec<_>>();
            let mut runs=Vec::new();
            self.fresh_runs(|(_,run,offset),range|runs.extend([run,offset,range.start,range.end]));
            let order=items.iter().map(|&it|self.items.iter().map(|(_,item)|item)
                .chain(self.fresh.iter().map(|r|&r.item)).position(|row|core::ptr::eq(row,it)).unwrap()).collect::<Vec<_>>();
            writeln!(f,"[{:?},{:?},{:?},{:?},{},{:?}]",updates,starts,held,runs,self.fresh.len(),order).unwrap();
        }
        items
    }
