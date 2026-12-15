"""Generate scratch-only method bodies. Keep the fixture files byte-identical."""
import os
import shutil
from workspace import mirror, method, suite, RUST, OUT, API
from run import build, join, run, rust, verify
from groups import production

TYPES = {
    "anonymous_text": "let d=k::key(self); Self{index:d[0],generation:d[1]}",
    "is_anonymous_text": "k::key(self)[2]!=0",
    "owner": "let d=k::key(self); Self{index:d[3],generation:d[4]}",
    "is_vertical": "k::call(&[3,self as u32,0])[0]!=0",
    "is_unsupported": "k::call(&[3,self as u32,0])[1]!=0",
    "reversed_physical_axes": "k::writing(self)",
    "node_no_own_inline_basis": "k::call(&[4,self.node_flags as u32])[0]!=0",
    "node_fixed_px_inline": "k::call(&[4,self.node_flags as u32])[1]!=0",
    "counts_equal": "k::hints(13,&[self,other])[0]!=0",
    "for_alignment": "let d=k::baseline(self,last,0,0,0); (d[0]!=0).then(||k::unit(d[1]))",
    "horizontal": "k::unit(k::baseline(self,last,container as u32,item as u32,height.raw() as u32)[2])",
    "static_space": 'unreachable!("private operation internal to K")',
    "static_offer": "k::offer(self,axis,origin,size)",
    "static_offset": "k::offset(self,axis,extent,margins,containing)",
    "forwarded": "k::forward(self,offset,fragment,tree)",
    "SubtreeDeps.replace": "*self=k::deps(*self,old,new);",
    "SubtreeHints.replace": "*self=k::replace(*self,old,new);",
}
RATIO = {
    "new": """let d=k::call(&[21,width.to_bits(),height.to_bits()]);
        Self{width:f32::from_bits(d[0]),height:f32::from_bits(d[1])}""",
    "preferred": """let d=k::call(&[7,value.is_some() as u32,value.map_or(0,|x|x.width.to_bits()),value.map_or(0,|x|x.height.to_bits()),0,0]);
        match d[0]{0=>Ok(None),1=>Ok(Some(Self{width:f32::from_bits(d[1]),height:f32::from_bits(d[2])})),
        2=>Err(UnitDiagnostic::NanInput),3=>Err(UnitDiagnostic::Saturated),_=>unreachable!()}""",
    "transfer": """let d=k::call(&[7,1,self.width.to_bits(),self.height.to_bits(),from.raw() as u32,to_width as u32]);
        assert_eq!(d[0],1); k::unit(d[3])""",
    "binary_parts": 'unreachable!("private operation internal to K")',
}
HOST = {
    "measure": "Ok(Self{axes,extent:k::measure(source,axes)?})",
    "offer": """let d=k::block(self.axes,self.extent,LayoutRect::default(),[U::ZERO;2]);
        assert_eq!((d[4],d[6]),(0,0)); [Available::Definite(k::unit(d[5])),Available::Definite(k::unit(d[7]))]""",
    "top_layer_style": "k::layer(authored)",
    "root_style": "k::root(self.axes,self.extent,authored,calc)",
    "used": "let d=k::block(self.axes,self.extent,rect,end_margin); [k::unit(d[2]),k::unit(d[3])]",
}
BUDGET = {
    "Budget.new": "let d=k::call(&[20,units]); Self{remaining:d[0],spent:d[1]}",
    "Budget.charge": """let d=k::call(&[6,self.remaining,self.spent,units,0,0]);
        self.remaining=d[1]; self.spent=d[2]; d[0]!=0""",
}
LEAF = {"LeafMetrics.fixed":"k::fixed(size)", "LeafMetrics.valid":"k::valid(*self,known)"}

def storage(src):
    path=src/"lib.rs"
    text=path.read_text()
    maps="\n".join((API/"oracle/adapter"/file).read_text() for file in ("map.rs","owners.rs"))
    text=text.replace("pub use hashbrown::{HashMap, HashSet};",maps)
    assert "use hashbrown" not in text
    for function,body in [
        ("new","Self(layout_k::la_hash_seed(0).unwrap())"),
        ("default","Self(layout_k::la_hash_seed(1).unwrap())"),
        ("finish","layout_k::la_hash_finish(self.0).unwrap()"),
        ("write","self.0=layout_k::la_hash_extend(self.0,bytes).unwrap();"),
    ]:
        text=method(text,function,body=body,start=text.index("impl DefaultHasher"))
    path.write_text(text)
    path=src/"pages.rs"
    text=path.read_text()
    for typ, args in [("u32","1,*self,0,0"),("FragmentId","2,self.0,0,0"),
                      ("NodeKey","3,self.index,self.generation,0"),("crate::SceneKey","4,self.0.index,self.0.generation,self.1")]:
        text=method(text,"slot",body="crate::bridge::page_slot("+args+")",start=text.index("impl PageKey for "+typ))
    a=text.index("const PAGES_PER_CHUNK:")
    b=text.index("#[cfg(test)]\nmod tests")
    body="\n".join((API/"oracle/adapter"/name).read_text() for name in ["marks.rs","pages.rs","accepted.rs","counters.rs"])
    path.write_text(text[:a]+body+"\n"+text[b:])
    assert path.read_text().endswith(text[b:])

    # Submit each count update as one K operation. The accepted table
    # returns copies, so remove the dereferences at its read sites.
    uncount="""if let Some(count) = state.patched_above.get_mut(&above) {
                *count -= 1;
                if *count == 0 {
                    state.patched_above.remove(&above);
                }
            }"""
    for file,old,new in [
        ("incremental/state.rs","owned: crate::no_std_collections::HashMap<FragmentId, usize>","owned: crate::no_std_collections::FragmentOwners"),
        ("incremental/state.rs","*owned.entry(id).or_default() += 1;","owned.hold(id);"),
        ("incremental/state.rs","owned.remove(&id).unwrap_or(0)","owned.take(id)"),
        ("incremental/state.rs","owned.into_iter().collect()","owned.entries().collect()"),
        ("job.rs","patched_above: Pages<u32>","patched_above: crate::pages::HeldCounts"),
        ("receipt.rs","above: &'a Pages<u32>","above: &'a crate::pages::HeldCounts"),
        ("receipt.rs","above: &Pages<u32>","above: &crate::pages::HeldCounts"),
        ("incremental.rs","*self.state.patched_above.get_or_insert_with(p, || 0) += 1;","self.state.patched_above.add(p);"),
        ("incremental/rollback.rs","*self.state.patched_above.get_or_insert_with(above, || 0) += 1;","self.state.patched_above.add(above);"),
        ("incremental.rs",uncount,"state.patched_above.subtract(above);"),
        ("job.rs","accepted_roots: Pages<(SpaceId, Solver, FragmentId)>","accepted_roots: crate::pages::AcceptedRoots"),
        ("incremental.rs",".accepted_roots\n            .get(&key)\n            .copied()",".accepted_roots\n            .get(&key)"),
        ("incremental/revalidate.rs","Some(&(old_space, old_solver, _))","Some((old_space, old_solver, _))"),
        ("incremental/revalidate.rs","accepted_roots.get(&node).map(|&(_, _, f)| f)","accepted_roots.get(&node).map(|(_, _, f)| f)"),
    ]:
        path=src/file
        text=path.read_text()
        assert text.count(old)==1,(file,old)
        path.write_text(text.replace(old,new))


def build_adapter():
    # Bring length resolution into the same K translation unit as the host.
    # Keep the independent probe artifacts for the differential check.
    source=OUT/"joined.lsrk"
    paths=production("lengths")+["oracle/probe.lsrk","oracle/adapter/root.lsrk"]
    source.write_text(join(paths))
    sites={target:verify(source,target) for target in ["native64","wasm32"]}
    build(source,"native64",["--emit-abi",OUT,"--static-lib",OUT/"libjoined.a"])
    build(source,"wasm32",["-o",OUT/"joined.wasm"])
    return sites


def prepare():
    work = mirror("integrated")
    src = work / "layout/api/src"
    with (src / "lib.rs").open("a") as f:
        f.write("\nmod bridge;\n")
    shutil.copyfile(API / "oracle/adapter/bridge.rs", src / "bridge.rs")
    for module, methods in [("types",TYPES),("ratio",RATIO),("host",HOST),("job",BUDGET),("leaf",LEAF)]:
        path = src / (module + ".rs")
        original = text = path.read_text()
        if module=="types":
            text = text.replace("pub const fn", "pub fn").replace("pub(crate) const fn", "pub(crate) fn")
        for key,body in methods.items():
            owner,_,name=key.rpartition(".")
            start = text.index("impl "+owner+" {") if owner else 0
            text = method(text,name,body=body.replace("k::","crate::bridge::"),start=start)
        if "#[cfg(test)]\nmod tests" in original:
            assert text.split("#[cfg(test)]\nmod tests")[-1]==original.split("#[cfg(test)]\nmod tests")[-1]
        path.write_text(text)
    storage(src)
    # The Rust carrier exposes the three decimal words for copying only.
    path=src/"percentage.rs"
    text=path.read_text()
    for field in ("coeff_lo","coeff_hi","exponent"):
        text=text.replace("    "+field+":","    pub(crate) "+field+":",1)
    path.write_text(text)
    for folder in ["tests","examples"]:
        for ref in (RUST/"layout/api"/folder).rglob("*.rs"):
            assert (work/ref.relative_to(RUST)).read_bytes()==ref.read_bytes()
    # laser emits a standalone Wasm module. The dependent's Wasm test
    # instead needs a relocatable object for rust-lld. Cross-compile the
    # generated C and its bindings with the same fixed-width transport.
    wasm = OUT / "wasm"
    wasm.mkdir(exist_ok=True)
    target = "wasm32-unknown-unknown"
    run("clang","--target="+target,"-ffreestanding","-DLASER_FREESTANDING",
        "-ffp-contract=off","-std=c11","-O3","-c",OUT/"joined.c","-o",wasm/"layout.o")
    run("llvm-ar","rcs",wasm/"libjoined.a",wasm/"layout.o")
    def binding(folder,*args):
        lib = folder / "liblayout_k.rlib"
        run("rustc","--edition=2024","--crate-type=rlib","--crate-name=layout_k","-Copt-level=3",
            *args,OUT/"joined.rs",f"-Lnative={folder}","-lstatic=joined","-o",lib,cwd=RUST)
        return f"-Ldependency={folder} --extern=layout_k={lib}"
    flags=binding(OUT)
    version=run("rustc","-vV",cwd=RUST,capture=True)
    host=next(line[6:] for line in version.splitlines() if line.startswith("host: "))
    key="CARGO_TARGET_"+host.upper().replace("-","_")+"_RUSTFLAGS"
    return work, {key:flags, "RUSTDOCFLAGS":flags,
                  "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS":binding(wasm,"--target",target)}

def integrated():
    work,env=prepare()
    result = [suite(work,p,"--","--include-ignored",env=env)
              for p in ["exact-layout","exact-layout-flex"]]
    # Some public methods have no callers in either suite. Run the same
    # generator against the adapter. Private annotations stay fixed here.
    flags = rust(work,"--target-dir",OUT/"target-integrated",env={**os.environ,**env})
    run("rustc",*flags,f"-Ldependency={OUT}",API/"oracle/check.rs","-o",OUT/"adapted",cwd=RUST)
    os.environ["LA_QUERIES"]=str(OUT/"lookups.txt")
    run(OUT/"adapted",OUT/"adapted.bin",OUT/"inputs.txt")
    assert (OUT/"adapted.bin").read_bytes()==(OUT/"cases.bin").read_bytes()
    run("rustc",*flags,f"-Ldependency={OUT}",API/"oracle/roots.rs","-o",OUT/"adapted-roots",cwd=RUST)
    run(OUT/"adapted-roots",OUT/"adapted-roots.bin")
    assert (OUT/"adapted-roots.bin").read_bytes()==(OUT/"roots.bin").read_bytes()
    run("rustc",*flags,f"-Ldependency={OUT}",API/"oracle/storage/session.rs","-o",OUT/"adapted-session",cwd=RUST)
    folder=OUT/"adapted-storage"
    folder.mkdir(exist_ok=True)
    for name in ("marks.in","pages.in"):
        shutil.copyfile(OUT/name,folder/name)
    run(OUT/"adapted-session",folder)
    for name in ("marks.bin","pages.bin"):
        assert (OUT/name).read_bytes()==(folder/name).read_bytes()
    run("rustc",*flags,f"-Ldependency={OUT}",API/"oracle/storage/maps.rs","-o",OUT/"adapted-maps",cwd=RUST)
    run(OUT/"adapted-maps",folder/"maps.bin", OUT/"maps.in")
    assert (OUT/"maps.bin").read_bytes()==(folder/"maps.bin").read_bytes()
    print("adapter reproduces public, joined host, storage and map generators")
    return result

if __name__=="__main__":
    build_adapter()
    integrated()
