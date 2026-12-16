"""Use the lead's scratch-only workspace copy and stock suite runner."""
import os, sys, shutil
from pathlib import Path
from run_tree import api, here, out, rust, run, siblings
sys.path.append(str(api/"oracle"))
import workspace as ws

def overlay():
    ws.OUT=out
    os.environ["TMPDIR"]=str(out)
    work=ws.mirror("tree_overlay")
    src=work/"layout/api/src"
    folder=here/"oracle/adapter"
    children=src/"style/children.rs"
    tests=children.read_text().split("#[test]",1)[1]
    children.write_text((folder/"children.rs").read_text()+"\n#[test]"+tests)
    style=src/"style.rs"
    s=style.read_text()
    s=ws.method(s,"renders_text",body="""
        let mut scan=TextScan::default();
        loop {
            if let Some(value)=scan.poll(text,NodeKey::default(),None,None,white_space) {return value}
        }""")
    s=s[:s.index("#[derive(Default)]\npub struct TextScan")]+(folder/"scan.rs").read_text()+s[s.index("const TEXT_PART_BYTES"):]
    style.write_text(s)
    projected(src)
    for name in ["tests","admission","order","children"]:
        path=Path("style")/(name+".rs")
        original=(rust/"layout/api/src"/path).read_text()
        adapted=(src/path).read_text()
        if name=="tests": assert adapted==original
        else: assert adapted[adapted.index("#[test]"):]==original[original.index("#[test]"):]
    return work

def integrate():
    work=overlay()
    from adapter.negative import check_calls
    check_calls(work/"layout/api/src")
    wasm=out/"wasm"
    wasm.mkdir(exist_ok=True)
    target="wasm32-unknown-unknown"
    objects=[]
    for stem in ["owner",*(Path(f).stem for f in siblings())]:
        obj=wasm/(stem+".o")
        run("clang","--target="+target,"-ffreestanding","-DLASER_FREESTANDING","-DLASER_WASM_STORAGE",
            "-ffp-contract=off","-std=c11","-O3","-c",stem+".c","-o",obj)
        objects.append(obj)
    (wasm/"libtree.a").unlink(missing_ok=True)
    run("llvm-ar","rcs",wasm/"libtree.a",*objects)
    def binding(path,*args):
        lib=path/"libtree_k.rlib"
        run("rustc","--edition=2024","--crate-type=rlib","--crate-name=tree_k","-Copt-level=3",
            *args,out/"tree.rs",f"-Lnative={path}","-lstatic=tree","-o",lib,cwd=rust)
        return f"-Ldependency={path} --extern=tree_k={lib}"
    flags=binding(out)
    host=next(line.split()[1] for line in run("rustc","-vV",cwd=rust).splitlines() if line.startswith("host:"))
    key="CARGO_TARGET_"+host.upper().replace("-","_")+"_RUSTFLAGS"
    env={key:flags, "RUSTDOCFLAGS":flags,
         "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS":binding(wasm,"--target",target)}
    return [ws.suite(work,p,"--","--include-ignored",env=env)
            for p in ["exact-layout","exact-layout-flex"]]

def projected(src):
    # The Rust tree lends its turn and a single slot. Only the ABI
    # representation is copied back. Rust still owns the Vec behind &mut.
    p=src/"style.rs"
    s=p.read_text()
    for name in ["is_grid_like","is_grid_lanes"]:
        s=ws.method(s,name,body=f"tree_k::la_display_{name}(self as u32).unwrap()")
    s=ws.method(s,"begin_turn",body="""
        if self.directory.is_empty() {self.directory.resize(24,0)}
        let a=&mut self.directory[..1];
        a[0]=self.turn.0;
        assert!(tree_k::la_tree_mutations_begin_turn(a).unwrap(),"turn counter exhausted");
        self.turn=Epoch(a[0]);
        self.turn""")
    s=ws.method(s,"turn",body="Epoch(tree_k::la_tree_mutations_turn(&[self.turn.0]).unwrap())")
    s=ws.method(s,"touch_local",body="""
        let mut row=[0u64;80];
        row[0]=self.turn.0;
        row[1]=1;
        let (g,slot)=&mut self.slots[key.index as usize];
        row[24]=u64::from(*g);
        row[25]=u64::from(slot.is_some());
        assert!(tree_k::la_tree_mutations_touch_local(&mut row,0,key.generation).unwrap(),"removed node");
        slot.as_mut().unwrap().epoch=Epoch(row[27]);""")
    s=s.replace("impl SimpleTree {","""impl SimpleTree {
    pub(crate) fn tree_k_removed(&mut self) -> &mut Vec<NodeKey> {
        let mut m=[0u64;8];
        m[6]=u64::from(self.removed.is_some());
        m[7]=self.removed.as_ref().map_or(0,|v| v.len() as u64);
        let count=tree_k::la_tree_mutations_removed_nodes(&mut m).unwrap();
        if m[6]!=0 && self.removed.is_none() {self.removed=Some(Vec::with_capacity(usize::try_from(count).unwrap()))}
        self.removed.as_mut().unwrap()
    }
    """,1)
    p.write_text(s)
    p=src/"job_tree.rs"
    s=p.read_text()
    start=s.index("impl TreeMutations for SimpleTree")
    for method,body in [("removed_nodes","self.tree_k_removed()"),("begin_turn","SimpleTree::begin_turn(self)"),
                        ("turn","SimpleTree::turn(self)"),("touch_local","SimpleTree::touch_local(self,node)")]:
        s=ws.method(s,method,body=body,start=start)
    p.write_text(s)
    p=src/"style/order.rs"
    tests=p.read_text().split("#[cfg(test)]\nmod tests",1)[1]
    p.write_text((here/"oracle/adapter/order.rs").read_text()+"\n#[cfg(test)]\nmod tests"+tests)
    p=src/"style/admission.rs"
    s=p.read_text()
    s=s[:s.index("#[derive(Default)]\nenum FlagEdit")]+(here/"oracle/adapter/flags.rs").read_text()+s[s.index("fn classify_part("):]
    p.write_text(s)
    from adapter.admit import install
    install(src, here/"oracle/adapter", ws.method)
    from adapter.reads import install as reads
    reads(src, here/"oracle/adapter", ws.method)
    from adapter.writes import install as writes
    writes(src,here/"oracle/adapter",ws.method)
    from adapter.undo import install as undo
    undo(src,here/"oracle/adapter",ws.method)
    from adapter.directory import install as directory
    directory(src,here/"oracle/adapter",ws.method)
    from adapter.holds import install as holds
    holds(src,here/"oracle/adapter")
    p=src/"style/state.rs"
    p.write_text(ws.method(p.read_text(),"state_text",body=(here/"oracle/adapter/refusal.rs").read_text()+(here/"oracle/adapter/debug.rs").read_text()+(here/"oracle/adapter/state.rs").read_text()))
    from adapter.calcs import install as calcs
    calcs(src,here/"oracle/adapter",ws.method)
    from adapter.pages import install as pages
    pages(src,here/"oracle/adapter",ws.method)
