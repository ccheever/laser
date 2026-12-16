// A fixed hasher keeps the iteration order of the unsorted loans reproducible.
type Rows<K,V>=std::collections::HashMap<K,V,std::hash::BuildHasherDefault<std::hash::DefaultHasher>>;
type Node=u32;
#[derive(Clone,Copy,PartialEq,Eq,Hash)]
struct StyleId(&'static str,usize);
impl StyleId {fn name(self)->&'static str {self.0}}
#[derive(Default)]
pub(super) struct DevStyleSnapshot {
    core_to_kernel:Rows<Node,u32>,
    tokens:Rows<(u32,StyleId),(Vec<String>,String)>,
}
pub(super) fn sweep()->usize {
    let mut snapshot=DevStyleSnapshot::default();
    let mut engine=super::k::ce_shell_new(1,1,1,1,1,0,0,0,1,1,1,1,1,0,0,1).unwrap();
    super::k::ce_shell_open(&mut engine,1,1).unwrap();
    let mut seed=0x51672a6e52u64;
    let mut rand=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let names=["","a","a\0","é","a.b","🚆","中","•••","\n"];
    let mut verified=0;
    for i in 0..1_000_000 {
        let n=rand();
        let node=match n%3 {0=>0,1=>u32::MAX,_=>rand() as u32};
        let view=match (n>>4)%3 {0=>0,1=>u32::MAX,_=>rand() as u32};
        snapshot.core_to_kernel.clear();
        snapshot.core_to_kernel.insert(!node,!view);
        if n&64!=0 {snapshot.core_to_kernel.insert(node,view);}
        snapshot.tokens.clear();
        for j in 0..(n>>8) as usize%9 {
            let name=names[rand() as usize%names.len()];
            let text=names[rand() as usize%names.len()].repeat(rand() as usize%5);
            let owner=if rand()&1==0 {view}else{!view};
            snapshot.tokens.insert((owner,StyleId(name,j)),(vec![],text));
        }
        let input=(n&128!=0).then_some(&snapshot);
        let expected=input.map(|s|s.node_tokens(node)).unwrap_or_default();
        assert_eq!(super::inspect_site_tokens(&engine,input,node),expected,"token rows at {i} seed {n}");
        let base=match n%4 {0=>0,1=>u32::MAX as u64-2,2=>u64::MAX-8,_=>1<<48};
        let count=(rand()%9) as u32;
        let index=match (n>>16)%5 {0=>base.wrapping_sub(1),1=>base,2=>rand(),_=>base+rand()%9};
        let turns:Vec<_>=(0..count).map(|p|base+u64::from(p)).collect();
        let expected=turns.iter().rposition(|&id|id==index).map_or(0,|p|p as u32+1);
        assert_eq!(super::k::ce_inspect_turn(&engine,base,count,index).unwrap(),expected,"{i} {n}");
        verified+=1;
    }
    verified
}
