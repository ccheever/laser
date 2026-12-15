// Carrier types for verbatim statements from mutation::script. No K linkage.
use std::ops::Range;
struct Slot(u32);
struct Mutation {slot:Slot}
struct Facts {tx_split:bool}
struct Plan {mutations:Vec<Mutation>,facts:Facts}
struct Census {split_regions:bool}
struct Edit;
impl Edit {
    fn at(_pos:usize,_original:&str, replacement:Option<String>)->String{replacement.unwrap()}
}
#[derive(Default)]
struct Page {
    activation_view:Option<Range<usize>>,
    edit_activation:Option<String>,
    region_edits:Vec<String>,
}

fn main(){
    let mut seed=0x14a87e23u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>13)%13};
    for count in [0,1,2,3,10,11,32,79] {
        for writes in [0,1,3,18] {
            let reached:Vec<_>=(0..count).map(|_|next()).collect();
            let ids:Vec<_>=(0..writes).map(|_|next()).collect();
            let plan=Plan{facts:Facts{tx_split:false},mutations:ids.iter().map(|id|Mutation{slot:Slot(*id)}).collect()};
            let mut js=String::new();
            include!("slot-values.rs");
            println!("slots\t{reached:?}\t{ids:?}\t{js}");
        }
    }
    for i in [0usize,1,9,10,999,65536,u32::MAX as usize] {
        let mut page=Page::default();
        let census=Census{split_regions:true};
        let excluded:Vec<usize>=Vec::new();
        let init="函数(2)";
        let mut js=String::new();
        include!("slot-declaration.rs");
        println!("declare\t{i}\t0\t{init}\t{js}");
        println!("declare\t{i}\t1\t{init}\t{}",page.region_edits[0]);
    }
    for tx_split in [false,true] {
        for view in ["","漢字","(x+y)"] {
            for tables in [None,Some(0..0),Some(0..4),Some(1..3),Some(4..4)] {
                let plan=Plan{facts:Facts{tx_split},mutations:vec![]};
                let mut page=Page::default();
                let mut activation="𝄞".to_string();
                let js="aéz".to_string();
                let edit_tables=tables.clone();
                include!("activation.rs");
                let absent=u32::MAX as usize;
                let offset=page.activation_view.unwrap_or(absent..absent);
                let span=tables.unwrap_or(absent..absent);
                let output=page.edit_activation.unwrap_or(activation);
                println!("emit\t{}\t{view}\t{}\t{}\t{}\t{}\t{output}",tx_split as u8,span.start,span.end,offset.start,offset.end);
            }
        }
    }
}
