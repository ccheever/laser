"""Install the session stores in the scratch crate after the other adapters."""
from pathlib import Path


def install(pkg, oracle, lib):
    if "delta_buf: delta::Frame," in lib:
        # Delta has already bound each of these loans. The lead binds
        # PoppedVisits after replacing the entire flight module.
        for field in ("roots: delta::Roots","sent_nodes: delta::Generations",
                      "test_ids: delta::Labels", *[name+": delta::Rows" for name in
                      ("sent_entry_nodes","sent_inert","cover_roots","prev_quiet",
                       "sent_children","scrollables")]):
            assert field+"," in lib,field
        # Flight now wraps both publications in a Vec-specific method.
        # Restore the two call sites expected by navigation.install_visits,
        # which installs a single retained header for publish and view.
        flight=pkg/"src/flight.rs"
        source=flight.read_text()
        helper="    fn publish_visits(&mut self, visits: &[u64]) {"
        if helper in source:
            start=source.rindex("    #[cfg(",0,source.index(helper))
            end=source.index("\n    }",source.index(helper))+6
            source=source[:start]+source[end:]
            for before,after in [
                ("self.publish_visits(&self.engine.back_popped_visits());",
                 "self.snapshot_back_popped = self.engine.back_popped_visits();"),
                ("self.publish_visits(&[]);","self.snapshot_back_popped.clear();")]:
                assert source.count(before)==1
                source=source.replace(before,after)
            flight.write_text(source)
        return lib
    shared=oracle.parents[1]/"shared/oracle"
    body=(shared/"rows.rs").read_text()+(shared/"retained.rs").read_text()
    body+=(oracle/"adapter/banks.rs").read_text()
    for owner in ("Children","Generations"):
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
        ("scrollables","BTreeSet<u32>","BTreeSet::new()","Members"),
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
    return install_sets(pkg,oracle,lib)+"\nmod ah_banks;\n"

def install_sets(pkg,oracle,lib):
    src=pkg/"src"
    state=src/"ah_banks.rs"
    state.write_text(state.read_text()+(oracle/"adapter/stores.rs").read_text())

    for field in ("sent_inert","sent_entry_nodes","cover_roots","test_ids"):
        new="ah_banks::Labels" if field=="test_ids" else "ah_banks::Members"
        for old,repl in ([("HashMap<u32, String>",new),("HashMap::with_capacity(256)",new+"::default()")]
                if field=="test_ids" else [("BTreeSet<u32>",new),("BTreeSet::new()",new+"::default()")]):
            before=f"{field}: {old},"
            assert lib.count(before)==1,before
            lib=lib.replace(before,f"{field}: {repl},")

    # Adapt the consumer loans in the scratch package only. The aggregate
    # installs delta, dialogs and native views before this group.
    for p in [src/"delta.rs",src/"ah_delta_loan.rs",src/"native_views.rs",
              src/"ah_nv_loan.rs",src/"dialogs.rs"]:
        if not p.exists(): continue
        s=p.read_text()
        for param in ("entry_nodes","entries","cover_roots","cover"):
            s=s.replace(param+": &BTreeSet<u32>",param+": &crate::ah_banks::Members")
        if p.name=="delta.rs":
            s=s.replace("let cur_entries: BTreeSet<u32>", "let cur_entries: crate::ah_banks::Members")
            s=s.replace("for &id in self.sent_entry_nodes.union(&cur_entries)",
                        "for id in self.sent_entry_nodes.merge(&cur_entries,false)")
            s=s.replace("for &id in self.cover_roots.symmetric_difference(&covered)",
                        "for id in self.cover_roots.merge(&covered,true)")
            s=s.replace("let mut fresh = HashMap::new();\n            let next = (self.engine).test_identifiers",
                        "let mut fresh = crate::ah_banks::Labels::default();\n            let next = (self.engine).test_identifiers")
            s=s.replace("fresh.insert(id, name.to_owned());","fresh.insert(id, name);")
            s=s.replace('self.test_ids.get(&id).map_or("", String::as_str)','self.test_ids.get(&id).unwrap_or("")')
            assert "Labels::default()" in s and s.count(".merge(&")>=2
        if p.name=="dialogs.rs":
            s=s.replace("&std::collections::HashMap<u32, String>", "&crate::ah_banks::Labels")
            s=s.replace("Option<&HashMap<u32, String>>","Option<&crate::ah_banks::Labels>")
            s=s.replace("test_ids.get(&id).cloned()","test_ids.get(&id).map(str::to_owned)")
            s=s.replace('map.get(&id).map_or("", |v| v.as_str())','map.get(&id).unwrap_or("")')
        p.write_text(s)
    return lib
