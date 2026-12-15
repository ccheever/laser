include!("schema_cases.rs");
mod k {include!(env!("TABLE_BRIDGE"));}
mod sanitize {include!("escape.rs");}
mod host {include!("inspector.rs");}
include!("census.rs");
use serde_json::{Value,json};
use std::collections::BTreeMap;
struct Census {
    edit_only:bool,
    edit_scripts:Option<()>,
    sites:Vec<Value>,
    styles:BTreeMap<usize,String>,
}
struct Item {name:usize}
struct Plan {resources:Vec<Item>,mutations:Vec<Item>,slots:Vec<Item>,texts:Vec<String>}
impl Plan {fn str(&self,i:usize)->&str{&self.texts[i]}}
mod exact_plan_observe {
    pub(super) fn state_schema(plan:&super::Plan)->Result<String,String>{Ok(plan.texts[0].clone())}
}
fn compare(plan:&Plan,census:&Census,reached:&[u32])->Result<(),String>{
    let mut js=String::new();
    let mut edit_tables=None;
    include!("table-reference.rs");
    let want=js;
    let range=edit_tables;
    let mut js=String::new();
    let mut edit_tables=None;
    include!("table-adapter.rs");
    assert_eq!(want,js);
    assert_eq!(range,edit_tables);
    Ok(())
}
fn main(){
    let mut state=0x566ffd30u32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state^(state>>15)};
    let words=["","hello","é","</script>","-->","\u{2028}x\u{2029}","'\\\"","\x00\x1f\n","𝄞"];
    let count=1_000_000;
    for n in 0..count {
        schema::compare(next()).unwrap();
        let mut name=||words[next() as usize%words.len()].to_owned();
        let texts=vec![name(),name(),name(),name()];
        let mut items=|n:u32|(0..n).map(|_|Item{name:next() as usize%4}).collect();
        let plan=Plan{resources:items(n%3), mutations:items((n/3)%3), slots:items(3),texts};
        let number=f64::from_bits((next() as u64)<<32|next() as u64);
        let mut sites=vec![json!({"n":number,"a":[null,false,true,plan.str(2),n, -(n as i64)-1],"empty":{}})];
        if n==0 {sites.push(json!("'\\<".repeat(65536)));}
        if n%23==8 {sites.clear();}
        let census=Census{edit_only:n%7==1,edit_scripts:(n%2==0).then_some(()),sites,
            styles:BTreeMap::from([(next() as usize,plan.texts[1].clone()),(0,"\n".into())])};
        compare(&plan,&census,&[1,0,2][..(n%4) as usize]).unwrap();
    }
    println!("{count}");
}
