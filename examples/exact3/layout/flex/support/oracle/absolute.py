from geo import wrap
import re
def change(s,old,new):
    assert s.count(old)==1,(s.count(old),old)
    return s.replace(old,new)

def wire(src,ab,replace,base):
    adapter=base/"adapter"
    common=base.parents[1]/"layout/oracle/adapter"
    geo=src/"geometry.rs"
    geo.write_text(geo.read_text().replace("\nfn container_words(","\npub(crate) fn container_words("))
    api=src.parents[1]/"api/src"
    assert api.resolve().is_relative_to(src.resolve().parents[1])
    with (api/"scroll.rs").open("a") as f:f.write("\n"+(common/"scroll_view.rs").read_text())
    ab+="\n"+(adapter/"abs_wire.rs").read_text()
    if replace:
        ab=replace(ab,"place_simple_abs_children",(adapter/"abs_place.rs").read_text())
        ab=replace(ab,"solve_abs_only_flex",(adapter/"abs_root.rs").read_text())
        return ab+"\n"+(common/"finish_adapter.rs").read_text()
    with (api/"job/cold.rs").open("a") as f:f.write("\n"+(base/"factory.rs").read_text())
    return trace(ab,base)

def trace(ab,base):
    a=ab.index("        let cinfo = tree.node_info(ch);")
    b=ab.index("\n    }\n    Some(())",a)
    s=ab[a:b]
    s=change(s,"        let cs = cinfo.style;","""        let cs = cinfo.style;
        let mut d=abs_input(tree,ch,&cinfo,parent,parent_size,parent_border,cold,placed.len(),bounds);
        let mut v=[0;29];let mut q=[0;48];let mut asks=vec![];
        let result=(||->Option<()>{""")
    s=change(s,"            continue;\n        }\n        let child_slot", "            q[0]=1;return Some(());\n        }\n        let child_slot")
    s=change(s,"let csolver = super::patch::solver_for_display(cs.display);","""let csolver = super::patch::solver_for_display(cs.display);
            q[43]=child_slot as u32;q[44]=csolver as u32;
            q[1..19].copy_from_slice(&super::support::space_words(&child_space));""")
    s=change(s,"ctx.arena.reuse_child_if_matches(","v[0]=2;asks.push(3);ctx.arena.reuse_child_if_matches(")
    s=change(s,"cold.lookup_cached(","v[1]=2;asks.push(4);cold.lookup_cached(")
    s=change(s,"(id, None)","if v[1]==2{v[1]=1;}else{v[0]=1;}(id, None)")
    s=change(s,"let id = solve_child_container(","v[2]=2;asks.push(5);let id = solve_child_container(")
    s=change(s,"let crun = cold\n","v[2]=1;let crun = cold\n")
    s=change(s,"if !oof_empty {","abs_answer(&mut v,sz,ov,oof_empty,child_run);if !oof_empty {q[0]=6;")
    s=change(s,"            let offset = LayoutPoint { x, y };\n            if cold.recording_obs() {","""            let offset = LayoutPoint { x, y };
            q[0]=7;q[23]=w.raw() as u32;q[24]=h.raw() as u32;
            q[32]=x.raw() as u32;q[33]=y.raw() as u32;
            if cold.recording_obs() {q[45]=if child_run.is_some(){2}else{3};""")
    s=change(s,"            continue;","            return Some(());")
    def read(m):
        return """{let known="""+m[1]+""";let i=asks.len()/4;
        asks.extend([2,raw(known[0]),raw(known[1]),bits(known.map(|x|x.is_some()))]);
        let r="""+m[0][:-1].replace(m[1],"known")+""";abs_measure(&mut v,i,r);r?}"""
    s,n=re.subn(r"measure_leaf_cached\(\s*tree,\s*ch,\s*src.as_ref\(\),\s*env,\s*(\[[^\]]+\]),\s*cold.leaf_memos,\s*\)\?",read,s)
    assert n==6,n
    s=change(s,"let src = tree.leaf_source(ch).flatten()?;","let src = tree.leaf_source(ch).flatten().or_else(||{v[11]=3;None})?;")
    s=change(s,"let cid = ctx.arena.insert_leaf_in_space(","""q[0]=8;q[1..19].copy_from_slice(&super::support::space_words(&child_space));
        q[23..28].copy_from_slice(&[w.raw() as u32,h.raw() as u32,raw(child_bl),child_bl.is_some() as u32,cproof as u32]);
        q[28..32].copy_from_slice(&pad.map(|x|x.raw() as u32));
        q[32]=x.raw() as u32;q[33]=y.raw() as u32;
        q[47]=(!is_leaf && cs.display==Display::Block) as u32;
        let cid = ctx.arena.insert_leaf_in_space(""")
    s=change(s,"let crun = cold.alloc_serial();","""q[44]=super::patch::solver_for_display(cs.display) as u32;q[45]=1;
            q[46]=(size[0].is_none() && stretch_x.is_none()) as u32;
            let crun = cold.alloc_serial();""")
    s+="""
        Some(())})();
        if q[0]>=7{q[34..42].copy_from_slice(&abs_bounds(bounds));}
        let size=d.len() as u32;
        d.extend(v);d.extend(asks);let mut out=vec![size];out.extend(q);
        super::support::save_s(34,&d,&out);result?;"""
    ab=ab[:a]+s+ab[b:]
    ab=change(ab,"let mut placed = ChildList::with_hint(abs_count);","""q[0]=1;q[1]=size.width.raw() as u32;q[2]=size.height.raw() as u32;
    q[3..7].copy_from_slice(&abs_sides(c.metrics.border));q[7..11].copy_from_slice(&abs_sides(c.metrics.padding));
    q[11..15].copy_from_slice(&abs_sides(s.border));q[15]=abs_count as u32;q[16]=rec_obs as u32;
    let mut placed = ChildList::with_hint(abs_count);""")
    ab=change(ab,"budget.charge((abs_count as u32) * 3 + 3);","""d[102]=1;d[104..112].copy_from_slice(&abs_bounds(&bounds));
    let amount=(abs_count as u32)*3+3;budget.charge(amount);q[17]=amount;""")
    ab=wrap(ab,"solve_abs_only_flex",0,"let mut d=abs_parent(s,space,ctx.tree,abs_count,cold,key.is_some());let mut q=[0;33];","""
if let Some(id)=answer{
    q[0]=2;q[18]=key.is_some() as u32;
    ctx.arena.with(id,|f|{
        q[19]=f.proof as u32;
        if let Some(sc)=&f.scroll{q[20]=1;q[21..25].copy_from_slice(&abs_rect(sc.port));q[25..29].copy_from_slice(&abs_rect(sc.overflow));}
        q[29..33].copy_from_slice(&abs_rect(f.overflow));
    });
}
super::support::save_s(35,&d,&q);""")
    return ab+"\n"+(base/"abs_samples.rs").read_text()
