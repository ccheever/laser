"""Lend the same page directories to the job, scene and transaction."""
from pathlib import Path


def install(src,api):
    path=src/"pages.rs"
    original=path.read_text()
    start=original.index("const PAGES_PER_CHUNK:")
    tests=original.index("#[cfg(test)]\nmod tests")
    adapter=api/"oracle/adapter"
    body="\n".join((adapter/name).read_text() for name in ("marks.rs","pages.rs","accepted.rs","counters.rs"))
    path.write_text(original[:start]+"use jobs_k::ffi as layout_k;\n"+body+"\n"+original[tests:])
    assert path.read_text().endswith(original[tests:])
    # The lead's accepted root read returns a copy. HeldCounts changes
    # a complete counter in K without lending a mutable reference.
    decrement="""if let Some(count) = state.patched_above.get_mut(&above) {
                *count -= 1;
                if *count == 0 {
                    state.patched_above.remove(&above);
                }
            }"""
    for module,old,new in [
        ("job","accepted_roots: Pages<(SpaceId, Solver, FragmentId)>","accepted_roots: crate::pages::AcceptedRoots"),
        ("incremental",".accepted_roots\n            .get(&key)\n            .copied()",".accepted_roots\n            .get(&key)"),
        ("incremental/revalidate","Some(&(old_space, old_solver, _))","Some((old_space, old_solver, _))"),
        ("incremental/revalidate","accepted_roots.get(&node).map(|&(_, _, f)| f)","accepted_roots.get(&node).map(|(_, _, f)| f)"),
        ("job","patched_above: Pages<u32>","patched_above: crate::pages::HeldCounts"),
        ("receipt","above: &'a Pages<u32>","above: &'a crate::pages::HeldCounts"),
        ("receipt","above: &Pages<u32>","above: &crate::pages::HeldCounts"),
        ("incremental","*self.state.patched_above.get_or_insert_with(p, || 0) += 1;","self.state.patched_above.add(p);"),
        ("incremental/rollback","*self.state.patched_above.get_or_insert_with(above, || 0) += 1;","self.state.patched_above.add(above);"),
        ("incremental",decrement,"state.patched_above.subtract(above);")
    ]:
        path=src/(module+".rs")
        s=path.read_text()
        assert s.count(old)==1,(module,old)
        path.write_text(s.replace(old,new))
