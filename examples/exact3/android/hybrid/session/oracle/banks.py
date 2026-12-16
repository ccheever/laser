"""Install the session stores in the scratch crate after the other adapters."""
from pathlib import Path


def install(pkg, oracle, lib):
    shared=oracle.parents[1]/"shared/oracle"
    body=(shared/"rows.rs").read_text()+(shared/"retained.rs").read_text()
    body+=(oracle/"adapter/banks.rs").read_text()
    for owner in ("Children","Generations","Scrollables"):
        body+="""
impl std::ops::Deref for OWNER {
    type Target=Rows;
    fn deref(&self) -> &Rows { &self.0 }
}
impl std::ops::DerefMut for OWNER {
    fn deref_mut(&mut self) -> &mut Rows { &mut self.0 }
}
""".replace("OWNER",owner)
    (pkg/"src/ah_banks.rs").write_text(body)
    fields=[
        ("roots","Vec<u32>","Vec::new()","Roots"),
        ("sent_nodes","HashMap<u32, u32>","HashMap::with_capacity(512)","Generations"),
        ("sent_children","HashMap<u32, Vec<u32>>","HashMap::with_capacity(256)","Children"),
        ("prev_quiet","HashMap<u32, (u32, u32)>","HashMap::new()","Rows"),
        ("scrollables","BTreeSet<u32>","BTreeSet::new()","Scrollables"),
        ("snapshot_back_popped","Vec<u64>","Vec::new()","Visits"),
    ]
    for field,typ,init,owner in fields:
        for old,new in [(typ,"ah_banks::"+owner),(init,"ah_banks::"+owner+"::default()")]:
            before=f"{field}: {old},"
            assert lib.count(before)==1,before
            lib=lib.replace(before,f"{field}: {new},")
    # Adapt only the borrowed argument and result types in these consumers.
    # Their algorithms and tests stay unchanged.
    p=pkg/"src/delta.rs"
    s=p.read_text().replace("self.roots.clear();","")
    s=s.replace("self.roots.extend_from_slice(","self.roots.publish(")
    s=s.replace("self.prev_quiet.insert(id, qbits) != Some(qbits)",
                "self.prev_quiet.replace(id, &[qbits.0, qbits.1])")
    s=s.replace("self.scrollables.iter().copied()","self.scrollables.iter()")
    s=s.replace("self.sent_children.insert(id, item.children.clone())",
                "self.sent_children.replace(id, &item.children)")
    for key in ("&id","&n.node"):
        call=f"self.sent_children.get({key})"
        s=s.replace(call+".map(Vec::as_slice)",call)
    assert "self.roots.publish(" in s and "self.prev_quiet.replace(" in s
    p.write_text(s)
    p=pkg/"src/flight.rs"
    s=p.read_text()
    before="self.snapshot_back_popped = self.engine.back_popped_visits();"
    assert before in s
    p.write_text(s.replace(before,"self.snapshot_back_popped.publish(&self.engine.back_popped_visits());"))
    return lib+"\nmod ah_banks;\n"
