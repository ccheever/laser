use crate::pinned_plan as exact_plan;
use exact_plan::BindingKind;
struct Node {node_type:u8, bindings:Vec<usize>}
struct Binding {kind:BindingKind, id:u16}
struct Plan {nodes:Vec<Node>, bindings:Vec<Binding>}
impl Plan {fn binding(&self,i:&usize)->&Binding { &self.bindings[*i] }}
pub(super) fn compare(){
    let mut seed=0x86ad7312u32;
    let (mut checked,mut found)=(0,0);
    for i in 0..1_000_000 {
        let mut draw=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>16};
        let mut p=Plan{nodes:Vec::new(),bindings:Vec::new()};
        let (mut nodes,mut kinds,mut ids)=(Vec::new(),Vec::new(),Vec::new());
        for _ in 0..draw()%7 {
            let node_type=(3+draw()%3) as u8;
            let mut n=Node{node_type,bindings:Vec::new()};
            for _ in 0..draw()%5 {
                let kind=BindingKind::ALL[(draw()%2) as usize];
                let id=(36+draw()%3) as u16;
                n.bindings.push(p.bindings.len());
                p.bindings.push(Binding{kind,id});
                nodes.push(node_type);
                kinds.push(kind as u8);
                ids.push(u32::from(id));
            }
            p.nodes.push(n);
        }
        let want=has_virtualized_list(&p);
        assert_eq!(crate::k::web_transaction_virtualized(&nodes,&kinds,&ids).unwrap(),want,
                   "case {i} {nodes:?} {kinds:?} {ids:?}");
        checked+=1;
        found+=usize::from(want);
    }
    assert!(found>0 && found<checked);
    println!("{}",serde_json::json!({"plans":checked,"virtualized":found}));
}
