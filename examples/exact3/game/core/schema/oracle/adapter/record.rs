#[derive(Default)]
pub(crate) struct SchemaOutside {
    pub bank: RefCell<Dependencies>,
    #[cfg(debug_assertions)]
    pub sites: RefCell<Vec<(Dependency,exact_game_store::At)>>,
}

impl Dependency {
    fn schema_words(self) -> [u64; 3] {
        use Dependency::*;
        match self {
            Row(a,b) => [0,a as u64,b as u64],
            Column(a) => [1,a as u64,0],
            Resource(a) => [2,a as u64,0],
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            Look(a,b) => [3,a,b],
            Life(a) => [4,a as u64,0],
            Lives => [5,0,0],
            Epoch(a) => [6,a as u64,0],
            Tick => [7,0,0],
            Revision => [8,0,0],
            Reset => [9,0,0],
            Before((hi,lo)) => [10,(u64::from(hi)<<32)|u64::from(lo),0],
        }
    }

    fn schema_read(row: &[u64]) -> Self {
        use Dependency::*;
        let (a,b)=(row[1],row[2]);
        match row[0] {
            0 => Row(a as usize,b as u32),
            1 => Column(a as usize),
            2 => Resource(a as usize),
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            3 => Look(a,b),
            4 => Life(a as u32),
            5 => Lives,
            6 => Epoch(a as u32),
            7 => Tick,
            8 => Revision,
            9 => Reset,
            10 => Before(((a>>32) as u32, a as u32)),
            _ => panic!("unknown read dependency"),
        }
    }
}

impl Recorder<'_> {
    fn row(&self, slot: usize, entity: Entity) {
        self.schema_step(17,[slot as u64,entity.index as u64,entity.generation as u64],None);
    }

    pub fn record(&self, dep: Dependency) {
        self.schema_step(16,dep.schema_words(),None);
    }

    fn schema_step(&self, op: u32, [x,y,z]: [u64;3], _site: Option<exact_game_store::At>) {
        let active=self.active.get();
        let owner=self.owner.get();
        let mut bank=if active {&self.reads} else {&self.outside.bank}.borrow_mut();
        let count=bank.other.len();
        let mut local=[0u64;96];
        let mut large;
        let size=3*(count+1);
        let entries=if size<=local.len() {
            &mut local[..size]
        } else {
            large=vec![0;size];
            &mut large[..]
        };
        for (row,dep) in entries.chunks_exact_mut(3).zip(&bank.other) {
            row.copy_from_slice(&dep.schema_words());
        }
        #[cfg(debug_assertions)]
        let faults=self.faults;
        #[cfg(not(debug_assertions))]
        let faults=0;
        let result=loop {
            let r=crate::gc::gc_schema_record(active,owner.is_some(),owner.map_or(0,|e|e.index),
                owner.map_or(0,|e|e.generation),faults,bank.first,count.try_into().unwrap(),
                op,x,y,z,&mut bank.own,entries).unwrap();
            if r.code!=1 { break r; }
            let need=usize::try_from(x/64).unwrap();
            assert!(need>bank.own.len());
            bank.own.resize(need,0);
        };
        assert_eq!(result.code,0);
        bank.first=result.first;
        bank.own.truncate(result.words as usize);
        if result.count as usize>count {
            let dep=Dependency::schema_read(&entries[3*count..]);
            bank.other.push(dep);
            #[cfg(debug_assertions)]
            if !active {
                if let Some(at)=_site { self.outside.sites.borrow_mut().push((dep,at)); }
            }
        }
        if result.deadline!=u32::MAX {
            let i=result.deadline as usize;
            bank.other[i]=Dependency::schema_read(&entries[3*i..]);
            self.wake.set(Some(crate::present::scopes::wake_due));
        }
    }
}
