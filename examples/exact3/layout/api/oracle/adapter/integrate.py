"""Generate scratch-only method bodies. Keep the fixture files byte-identical."""
import os
import shutil
from workspace import mirror, method, suite, RUST, OUT, API
from run import run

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
    for folder in ["tests","examples"]:
        for ref in (RUST/"layout/api"/folder).rglob("*.rs"):
            assert (work/ref.relative_to(RUST)).read_bytes()==ref.read_bytes()
    lib = OUT / "liblayout_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=layout_k","-Copt-level=3",
        OUT/"layout.rs",f"-Lnative={OUT}","-lstatic=layout","-o",lib,cwd=RUST)
    flags=f"-Ldependency={OUT} --extern=layout_k={lib}"
    return work, {"RUSTFLAGS":flags, "RUSTDOCFLAGS":flags}

def integrated():
    work,env=prepare()
    return [suite(work,"exact-layout","--","--include-ignored",env=env),
            suite(work,"exact-layout-flex",env=env)]

if __name__=="__main__":
    integrated()
