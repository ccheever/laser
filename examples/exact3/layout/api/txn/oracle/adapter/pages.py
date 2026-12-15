"""Use the lead's accepted and counter tables in the actual job."""
from pathlib import Path

def install(src):
    adapter=Path(__file__).resolve().parents[3]/"oracle/adapter"
    token=(adapter/"pages.rs").read_text().split("fn token(",1)[1].split("\n}",1)[0]
    bridge="fn token("+token+"\n}\n"
    bridge+="\n".join((adapter/name).read_text() for name in ("accepted.rs","counters.rs"))
    bridge=bridge.replace("layout_k::","txn_k::")
    # Expose the prior count to the existing transaction debit check.
    bridge=bridge.replace("fn subtract(&mut self, node: NodeKey) {","fn subtract(&mut self, node: NodeKey) -> Option<u32> {").replace("self.change(23, node.slot() as u64);","self.change(23, node.slot() as u64)")
    bridge+="""
impl HeldCounts {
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
