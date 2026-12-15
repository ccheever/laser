"""Use the lead's accepted and counter tables in the actual job."""
from pathlib import Path

def install(src):
    adapter=Path(__file__).resolve().parents[3]/"oracle/adapter"
    token=(adapter/"pages.rs").read_text().split("fn token(",1)[1].split("\n}",1)[0]
    bridge="fn token("+token+"\n}\n"
    bridge+="\n".join((adapter/name).read_text() for name in ("accepted.rs","counters.rs"))
    bridge=bridge.replace("layout_k::","txn_k::")
    bridge+="""
impl HeldCounts {
    pub(crate) fn txn_links(&mut self,node:NodeKey,fragment:FragmentId,restore:bool,parents:&[NodeKey])->usize {
        let keys:Vec<_>=parents.iter().map(|k|k.slot() as u64).collect();
        let mut moved=0;
        loop {
            let mut reply=[0;5];
            let code=txn_k::la_txn_move_links(node.slot() as u64,fragment.0,restore,&keys[moved..],
                &mut self.meta,&mut self.pool,&mut reply).unwrap();
            moved+=reply[3] as usize;
            match code {
                0=>{
                    assert_eq!(moved,keys.len());
                    if !restore && reply[0]!=0 {
                        let above=NodeKey{index:reply[4] as u32,generation:(reply[4]>>32) as u32};
                        let left=txn_k::la_txn_chain_debit(reply[0] as u32).unwrap();
                        assert_eq!(self.get(&above),(left!=0).then_some(left));
                    }
                    if reply[1]!=0 { self.meta.truncate(reply[1] as usize); self.meta.shrink_to_fit(); }
                    if let Some(size)=token(reply[2]) { self.pool.truncate(size); self.pool.shrink_to_fit(); }
                    return moved;
                }
                1 if restore=>self.meta.resize(reply[0] as usize,0),
                2 if restore=>self.pool.resize(reply[0] as usize,0),
                _=>panic!("refused chain transfer")
            }
        }
    }
    pub fn get(&self,node:&NodeKey)->Option<u32> {
        token(txn_k::la_table_read(&self.meta,&self.pool,24,node.slot() as u64,0).unwrap()).map(|n|n as u32)
    }
    #[cfg(test)]
    pub fn insert(&mut self,node:NodeKey,n:u32) {
        assert!(!self.contains_key(&node));
        for _ in 0..n { self.add(node); }
    }
}
"""
    with (src/"pages.rs").open("a") as f: f.write("\n"+bridge)
    for file,old,new in [
        ("job.rs","patched_above: Pages<u32>","patched_above: crate::pages::HeldCounts"),
        ("receipt.rs","above: &'a Pages<u32>","above: &'a crate::pages::HeldCounts"),
        ("receipt.rs","above: &Pages<u32>","above: &crate::pages::HeldCounts"),
        ("incremental.rs","*self.state.patched_above.get_or_insert_with(p, || 0) += 1;","self.state.patched_above.add(p);"),
        ("job.rs","accepted_roots: Pages<(SpaceId, Solver, FragmentId)>","accepted_roots: crate::pages::AcceptedRoots"),
        ("incremental.rs",".accepted_roots\n            .get(&key)\n            .copied()",".accepted_roots\n            .get(&key)"),
    ]:
        path=src/file
        text=path.read_text()
        assert text.count(old)==1,(file,old)
        path.write_text(text.replace(old,new))
