"""One-row loans to the editor. Only Rust can materialize references in a stock job."""
def install(src, folder, method):
    path=src/"style.rs"
    s=path.read_text()
    s=s.replace("impl LengthValue {", """impl LengthValue {
    fn tree_flags(self)->u32 {
        let (tag,word)=match self {
            Self::Auto=>(0,0),Self::Px(x)=>(1,x.to_bits()),Self::Percent(x)=>(2,x.to_bits()),
            Self::AuthoredPercent(_)=>(3,0),Self::Calc(x)=>(4,x.0),Self::Keyword(k)=>(5,k as u32),
        };
        tree_k::la_tree_project_length(tag,word).unwrap()
    }
    """,1)
    names=["is_percentage","is_zero_px","is_nonneg_finite_px","is_non_basis",
           "is_intrinsic_keyword","is_stretch","is_auto_or_intrinsic"]
    for i,name in enumerate(names):
        s=method(s,name,body=f"self.tree_flags()&{1<<i}!=0",start=s.index("impl LengthValue {"))
    start=s.index('impl FlexItemKeywords {')
    s=method(s,'get',start=start,body="""
        match tree_k::la_tree_project_flex(self.0.into(),u32::from(shift/2),0,false).unwrap(){
            0=>None,1=>Some(IntrinsicSizeKeyword::MinContent),2=>Some(IntrinsicSizeKeyword::MaxContent),
            3=>Some(IntrinsicSizeKeyword::FitContent),_=>unreachable!()
        }""")
    s=method(s,'set',start=start,body="""
        self.0=tree_k::la_tree_project_flex(self.0.into(),u32::from(shift/2),
            value.map_or(0,|v|v as u32),true).unwrap().try_into().unwrap()""")
    s=method(s,'next_version',body="""
        let revision=tree_k::la_tree_new_revision(self.0.get()).unwrap();
        if revision==0{panic!("text revision exhausted")}
        self.0.set(revision);
        TextVersion(revision)""")
    s=method(s,'bump_natural_gen',body="self.natural_gen=tree_k::la_tree_next_generation(self.natural_gen).unwrap()")
    s=method(s,'touch',start=s.index('impl SimpleTree {'),body="""
        let mut next=Some(key);
        let turn=self.turn;
        while let Some(k)=next {
            let n=self.node_mut(k);
            if !tree_k::la_tree_project_touch(n.epoch.0,turn.0).unwrap(){break}
            n.epoch=turn;
            next=n.parent;
        }""")
    s=method(s,'new',start=s.index("impl DependencyWalk {"),body="""
        let mut data=[0;33];
        tree_proof(&mut data,old,old_h);
        tree_proof(&mut data[11..],new,new_h);
        let active=tree_k::la_tree_project_deps(&mut data,false).unwrap()!=0;
        Self{next:next.filter(|_|active),old,new,old_h,new_h}""")
    s=method(s,'advance_deps',body="self.tree_deps(walk,left,None)")
    s+=(folder/"writes.rs").read_text()
    undo=src/"style/undo.rs"
    other=method(undo.read_text(),"adjust_crossed",body="""
        let mut w=DependencyWalk::new(next.take(),old,new,old_h,new_h);
        let mut left=usize::MAX;
        self.tree_deps(&mut w,&mut left,Some(crossed));""")
    for local in [False,True]:
        suffix="_local" if local else ""
        t=other if local else s
        t=method(t,"set_text"+suffix,body="self.tree_text(k,text,"+("Some(crossed)" if local else "None")+")")
        t=method(t,"set_paragraph_limit"+suffix,body="""
        if tree_k::la_tree_project_limit(self.node(key).paragraph_limit.map_or(0,|v|v.get()),
            limit.map_or(0,|v|v.get())).unwrap(){
            self.node_mut(key).paragraph_limit=limit;
            self.touch"""+suffix+"""(key);
            self.bump_natural_gen()
        }""")
        t=guards(t,2 if local else 1)
        if local:other=t
        else:s=t
    path.write_text(s)
    undo.write_text(other)

def guards(source, removals):
    import re
    cycle='assert_ne!(a, k, "cycle in layout tree");'
    index="assert!(index <= self.children(p).len() - usize::from(same_parent));"
    assert source.count(cycle)==source.count(index)==1
    source=source.replace(cycle,r'''if !tree_k::la_tree_ancestor_allowed(k.index,k.generation,a.index,a.generation).unwrap() {
                panic!("assertion `left != right` failed: cycle in layout tree\n  left: {:?}\n right: {:?}",a,k);
            }''').replace(index,'''assert!(tree_k::la_tree_position_allowed(index as u64,self.children(p).len() as u64,same_parent).unwrap(),
            "assertion failed: index <= self.children(p).len() - usize::from(same_parent)");''')
    source,n=re.subn(r'slot\.0 \+= 1;\s+assert!\(\s+slot\.0 < NodeKey::ANONYMOUS_TEXT,\s+"node generation exhausted"\s+\);',
        '''let allowed=tree_k::la_tree_can_recycle(slot.0.into()).unwrap();
        slot.0 += 1;
        assert!(allowed,"node generation exhausted");''',source)
    assert n==removals
    return source
