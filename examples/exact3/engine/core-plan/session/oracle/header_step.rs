use exact_plan::{SlotsId,Value};
use std::cell::Cell;
struct Plan { slots: Vec<()>, router: Option<SlotsId> }
struct Options { omit_first_slot_seed: bool, quadratic_rescan_seed: bool }
struct Slot { value: Value }
struct Slots { table: Vec<Slot>, seen: Cell<u64> }
impl core::ops::Index<usize> for Slots {
    type Output=Slot;
    fn index(&self,i:usize)->&Slot {
        self.seen.set(self.seen.get()*16+i as u64+1);
        &self.table[i]
    }
}
struct Graph { slots: Slots }
struct State { graph: Graph }

pub(super) fn cases() {
    for count in 0usize..=14 {
        for router in 0..=count {
            let p=Plan{slots:vec![();count],router:router.checked_sub(1).map(|id|SlotsId(id as u32))};
            for flags in 0..8 {
                let options=Options{omit_first_slot_seed:flags&2!=0,quadratic_rescan_seed:flags&4!=0};
                let table=(0..count).map(|i|Slot{value:Value::Bool(i%2==0)}).collect();
                let state=State{graph:Graph{slots:Slots{table,seen:Cell::new(0)}}};
                let mut out=Vec::new();
                let mut work=0;
                let work_items=&mut work;
                include!("original_header_step.rs");
                let hash=out.iter().fold(0u64,|sum,&b|sum.wrapping_mul(131)^u64::from(b));
                super::record(&format!("header_step_{count}"),232,"",&[],
                    &[count as u64,router as u64,flags],0,
                    &[work as u64,state.graph.slots.seen.get(),out.len() as u64,hash]);
            }
        }
    }
}
