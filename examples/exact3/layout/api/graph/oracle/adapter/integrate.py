"""Rewrite only the pinned fragment module in a disposable Cargo mirror."""
import os
from pathlib import Path
import re
import subprocess
from workspace import mirror, method, RUST
from run import run

HERE=Path(__file__).resolve().parent
OUT=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"graph"

def overlay(peers=True):
    work=mirror("graph_adapter")
    if peers:
        from adapter.peers import install
        install(work/"layout/api/src")
    path=work/"layout/api/src/fragment.rs"
    s=path.read_text()
    wire=HERE.parents[2]/"lists/oracle/wire.rs"

    s=s[:s.index("/// The releases the queue")] + s[s.index("#[derive(Default)]\npub(crate) struct Storage"):]
    s=s[:s.index("/// The column records of an arena")] + s[s.index("/// What a multi-column container"):]
    s=s[:s.index("    /// Column records by container")] + s[s.index("    /// Saved incremental records"):]
    s=s.replace("use crate::no_std_collections::HashMap;","").replace("collections::VecDeque, ","")
    s=re.sub(r"^    (?:Fragment|Space|Exclusions|Break|Lines)\(\w+\),\n","",s,flags=re.M)
    s=s[:s.index("    fn release_one")] + s[s.index("}\npub(crate) type Store"):]
    s=s[:s.index("impl ReleaseQueue {")] + s[s.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum CacheKind"):]
    s=s[:s.index("#[derive(Clone, Copy)]\nstruct CacheEntry")] + s[s.index("impl crate::pages::Pages<NodeCache>"):s.index("impl Drop for NodeCache")]
    s=s.replace("next: u32,","graph: Graph,").replace("    pending: Pending,","").replace("(Fragment, u32)","(Fragment, ())")
    s=s.replace("    natural_flags: crate::pages::Pages<(u64, u8)>,","")
    s=re.sub(r"    /// Cached subtree natural-size predicates.*\n","",s)
    s=s.replace(".pending.push_back(", ".graph.push_back(")
    s=s.replace("s.pending.len()","s.graph.fifo[0] as u32 as usize")
    s=s.replace("let s = self.store.borrow();\n        let mut counts","let mut s = self.store.borrow_mut();\n        let mut counts")
    s=s.replace(".map(|(slot, (_, n))| (FragmentId(slot as u32), *n as usize))",".map(|(slot, _)| (FragmentId(slot as u32), 0usize))")
    s=s.replace("counts.sort();","for (id,n) in &mut counts { *n=s.graph.slot(5,*id) as usize; } counts.sort();")
    s=method(s,"retain",body='assert_eq!(self.graph.slot(2,id),1,"unknown fragment");')
    s=method(s,"release_space",body="""
        self.graph.reserve(2);
        let (e,b)=self.spaces.release_edges(id);
        assert_eq!(k::la_graph_queue(&mut self.graph.fifo,4,opt(e.map(|x|x.0)),opt(b.map(|x|x.0)),0).unwrap(),1);
    """)
    s=method(s,"overflow_for_parent",body="overflow(self,style)")
    s=method(s,"normalize_for",body="normalize(*self,solver,deps,hints,style,has_leaf)")
    s=method(s,"empty",body="memo(epoch,env)")
    acquire="""
        f.children.hold(self);
        f.children.give();
        let mut s=self.store.borrow_mut();
    """
    s=method(s,"retain_space_inner",body="self.acquire(id,false,None);")
    s=method(s,"retain_space_edges",body="self.acquire(id,true,None);")
    s=s.replace("if list.len() > 8 {","if k::la_graph_later(true,list.len() as u64).unwrap() {")
    s=s.replace("if values.size_hint().1.is_none_or(|most| most > 8) {",
                "let upper=values.size_hint().1; if k::la_graph_later(upper.is_some(),upper.unwrap_or(0) as u64).unwrap() {")
    s=method(s,"intern_space_hashed",body="""
        let mut s=self.store.borrow_mut();
        let id=s.spaces.intern_hashed(norm,hash);
        s.acquire(id,true,None);
        id
    """)
    stamp="""let norm=normalize_space(space,deps,hints);
        let space_id=s.spaces.intern_hashed(norm,crate::space::fast_hash(&norm));"""
    s=method(s,"intern_space_for",body="""
        let norm=normalize_space(v,deps,hints);
        self.intern_space_hashed(norm,crate::space::fast_hash(&norm))
    """)
    prev="""
        let mut s=self.store.borrow_mut();
        let child=s.fragments.get(&parent)?.0.children.get(index)?.fragment;
        let mut dst=[0];
    """
    bodies={
        "own":"""if chunk.retain(&self.store) {
            let ids:Vec<_>=chunk.iter().map(|c|c.fragment.0).collect();
            let mut s=self.store.borrow_mut();
            assert!(k::la_graph_hold_chunk(&mut s.graph.slots,&ids).unwrap());
        }""",
        "column_record":"""let mut s=self.store.borrow_mut();
            let id=s.graph.column(node)?;
            s.graph.records.get(&id).cloned()""",
        "set_column_record":"self.store.borrow_mut().graph.install(node,record)",
        "retire_column_record":"""let mut s=self.store.borrow_mut();
            s.graph.retire_column(&self.store) || s.lanes.as_mut().is_some_and(|table|table.pop_one())""",
        "evict_column_records":"""self.evict_lanes_records(&keep);
            let keys:Vec<_>=self.store.borrow().graph.records.values().map(|r|r.node).collect();
            for node in keys {if !keep(node){assert!(self.set_column_record(node,None));}}""",
        "insert":acquire+"s.acquire(f.key.0,false,Some(&f)); s.publish(f,0)",
        "insert_in_space":acquire+stamp+"f.key=(space_id,epoch); s.acquire(space_id,true,Some(&f)); s.publish(f,1)",
        "insert_leaf_in_space":"let mut s=self.store.borrow_mut();"+stamp+"""
            s.acquire(space_id,true,None);
            s.publish(Fragment{node,key:(space_id,epoch),size,padding,border,baselines,bfc_block_offset,proof,..Default::default()},2)
        """,
        "prev_child_at":prev+"""
            let g=&mut s.graph;
            k::la_graph_previous(&mut g.slots,&g.rows,&[parent.0 as u64,index as u64,key(node),opt(Some(child.0))],&mut dst).unwrap().then_some((child,Epoch(dst[0])))
        """,
        "reuse_child_if_matches":prev+"""
            let norm=normalize_space(space,deps,hints);
            let found=s.spaces.lookup_hashed(&norm,crate::space::fast_hash(&norm));
            let g=&mut s.graph;
            k::la_graph_previous(&mut g.slots,&g.rows,&[parent.0 as u64,index as u64,key(node),opt(Some(child.0)),epoch.0,opt(found.map(|v|v.0))],&mut dst).unwrap().then_some(child)
        """,
        "fragment_count":"k::la_graph_count(&self.store.borrow().graph.slots).unwrap() as usize",
        "contains":"k::la_graph_live(&self.store.borrow().graph.slots,id.0).unwrap()",
        "release":"let mut s=self.store.borrow_mut(); s.graph.reserve(1); assert_eq!(s.graph.slot(3,id),1);",
        "has_pending_releases":"!self.release_queue().is_empty()",
        "natural_flag":"match self.store.borrow_mut().graph.flag(0,node,gen,slot,false){0=>None,1=>Some(false),3=>Some(true),_=>unreachable!()}",
        "set_natural_flag":"""let mut s=self.store.borrow_mut();
            if s.graph.flag(1,node,gen,slot,value)==0{
                let len=s.graph.flags.len();
                s.graph.flags.resize(len*2+3,0);
                assert_eq!(s.graph.flag(1,node,gen,slot,value),1);
            }""",
        "clear_natural":"self.store.borrow_mut().graph.flag(2,*node,0,0,false);",
        "retire_natural_flag":"self.store.borrow_mut().graph.flag(3,NodeKey::default(),0,0,false)!=0",
    }
    for name,body in bodies.items():
        s=method(s,name,body=body,start=s.index("impl FragmentArena {"))
    s=s.replace("let frag = &store.fragments", "store.graph.copy(id); let frag = &store.fragments")
    s=s.replace("let fa = &store.fragments","store.graph.copy(a); store.graph.copy(b); let fa = &store.fragments")
    s=method(s,"get",body="""let s=self.store.borrow();
        let row=s.graph.copy(id);
        let f=&s.fragments.get(&id).unwrap().0;
        Rc::new(decode(&row,f.children.clone(),f.out_of_flow.clone()))""",start=s.index("impl FragmentArena {"))
    if peers:
        s+='\nuse crate::list_wire as space_wire;\n'
    else:
        s+='\nmod space_wire { include!("'+str(wire)+'"); }\n'
    path.write_text(s+"\n"+"\n".join((HERE/f).read_text() for f in ["wire.rs","session.rs","cache.rs","columns.rs"]))
    for ref in (RUST/"layout/api/tests").rglob("*rs"):
        assert ref.read_bytes()==(work/ref.relative_to(RUST)).read_bytes()
    return work

def binding(folder=OUT):
    lib=folder/"libgraph_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=graph_k","-Copt-level=3",
        folder/"graph_api.rs",f"-Lnative={folder}","-lstatic=graph","-o",lib,cwd=RUST)
    flags=f"-Ldependency={folder} --extern=graph_k={lib}"
    return flags

def integrate(small=False):
    work=overlay()
    flags=binding()
    env={**os.environ,"CARGO_TARGET_DIR":str(OUT/"cargo"),"RUSTFLAGS":flags,"RUSTDOCFLAGS":flags}
    results=[]
    for pkg in (["exact-layout"] if small else ["exact-layout","exact-layout-columns"]):
        cmd=["cargo","test","--offline","--locked","-p",pkg]
        if small: cmd+=["--test","publication","--test","reuse"]
        cmd+=["--","--include-ignored"]
        log=OUT/(pkg+".log")
        with log.open("w") as f:
            p=subprocess.run(cmd,cwd=work,env=env,stdout=f,stderr=subprocess.STDOUT)
        output=log.read_text()
        if p.returncode:
            print(output[-3800:])
            p.check_returncode()
        counts=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",output)
        assert counts and all(c[1:]==("0","0") for c in counts)
        results.append(dict(command=" ".join(cmd),passed=sum(int(c[0]) for c in counts)))
        print(results[-1])
    return results

if __name__=="__main__":
    integrate("SMALL" in os.environ)
