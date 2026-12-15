"""Geometry observations and safe adapter support, exclusively in scratch."""
from pathlib import Path
import os
import shutil
from workspace import RUST, HERE, OUT, mirror, suite

VIEWS = {
    "ratio": "impl AspectRatio { pub fn fx_words(self)->[u32;2] { [self.width.to_bits(), self.height.to_bits()] } }",
    "percentage": "impl AuthoredPercentage { pub fn fx_words(self)->[u32;3] { [self.coeff_lo,self.coeff_hi,self.exponent as u32] } }",
    "style": "impl CalcTable { pub fn fx_entries(&self)->(&[CalcExpression],bool) { (&self.expressions,self.compare.is_some()) } }",
}
WIRE = HERE / "oracle/adapter/geo_wire.rs"


def project(work):
    dst = work / "layout/api"
    assert not dst.is_symlink() and OUT in dst.parents
    shutil.copytree(RUST / "layout/api", dst, dirs_exist_ok=True)
    for module, accessors in VIEWS.items():
        with (dst / f"src/{module}.rs").open("a") as f:
            f.write("\n" + accessors + "\n")


def wrap(src, method, ordinal, before, after):
    import re
    start = list(re.finditer(r"\bfn " + method + r"\(", src))[ordinal].start()
    opening = src.index("{", start)
    indent = src[src.rfind("\n",0,start)+1:start]
    end = src.index("\n" + (" " * (len(indent)-len(indent.lstrip()))) + "}", opening)
    return (src[:opening+1] + "\n" + before + "\nlet answer=(||{" + src[opening+1:end]
            + "\n})();\n" + after + "\nanswer" + src[end:])


def collect():
    work = mirror("georef")
    project(work)
    src = work / "layout/flex/src"
    path = src / "geometry.rs"
    body = path.read_text()
    for row in HOOKS:
        body = wrap(body, *row)
    path.write_text(body + "\n" + WIRE.read_text() + "\n" + (HERE/"oracle/geo_trace.rs").read_text())
    shutil.copyfile(HERE / "oracle/trace.rs", src / "trace.rs")
    with (src / "lib.rs").open("a") as f:
        f.write('\nmod trace;\n')
    raw = OUT / "geo.tsv"
    raw.write_text("")
    result = suite(work, env={"FX_TRACE": str(raw)})
    return result

HOOKS = [
    ("new",0,"","geo_result(0,style_words(s,basis,inline_basis,calc,include_gutter),calc,&[],answer.as_ref().map(metric_words));"),
    ("new",1,"","geo_result(1,container_words(s,space,calc),calc,&[],answer.as_ref().map(state_words));"),
    ("set_intrinsic_inline",0,"let old=state_words(self);",
     "let mut extra=old.to_vec(); extra.extend([border.raw() as u32,transfer_block as u32]); geo_result(2,style_words(style,[None;2],None,calc,true),calc,&extra,answer.as_ref().map(|_|state_words(self)));"),
    ("cross_alignment",0,"","geo_save(3,&cross_words(parent,item,cross), &[answer.0 as u32,answer.1 as u32]);"),
    ("clamp",0,"","geo_numeric(4,&metric_words(self),axis,0,v,&[answer.raw() as u32]);"),
    ("ratio",0,"","geo_numeric(5,&metric_words(self),to,s.writing.mode as u32,from,&[raw(answer),answer.is_some() as u32]);"),
    ("used_inner",0,"","geo_numeric(6,&state_words(self),axis,0,content,&[answer.raw() as u32]);"),
    ("point",0,"","geo_point(self,pos,child,inner,answer);"),
    ("unit",0,"","geo_save(8,&[raw as u32,(raw>>32) as u32], &[answer.raw() as u32]);"),
    ("solver",0,"","geo_save(9,&[s.display as u32],&[answer as u32]);"),
    ("physical",0,"","geo_save(10,&[axis as u32,w.mode as u32],&[answer as u32]);"),
    ("axis_sides",0,"","geo_save(11,&[axis as u32,w.mode as u32],&answer.map(|x| x as u32));"),
    ("sides",0,"","geo_save(12,&[axis as u32,self.writing.mode as u32,bits(self.reverse)],&answer.map(|x|x as u32));"),
    ("physical_reverse",0,"","geo_save(13,&[self.writing.mode as u32,bits(self.reverse)],&[bits(answer)]);"),
    ("dimensions",0,"","geo_save(14,&[size.width.raw() as u32,size.height.raw() as u32,writing.mode as u32],&answer.map(|x|x.raw() as u32));"),
    ("physical_size",0,"","geo_save(15,&[a[0].raw() as u32,a[1].raw() as u32,writing.mode as u32],&[answer.width.raw() as u32,answer.height.raw() as u32]);"),
    ("basis",0,"","geo_basis(self,false,answer);"),
    ("item_basis",0,"","geo_basis(self,true,answer);"),
    ("align",0,"","geo_save(17,&[s.align_items as u32,item.align_self as u32],&[answer as u32]);"),
    ("vertical",0,"","geo_save(18,&[w.mode as u32],&[answer as u32]);"),
    ("push_back",0,"let mut values=geo_order(self); values.extend([node.index,node.generation,hint as u32]);",
     "geo_save(19,&values,&[self.len() as u32,self.is_empty() as u32]);"),
    ("pop_front",0,"let values=geo_order(self);",
     "let n=answer.unwrap_or_default(); geo_save(20,&values,&[self.len() as u32,self.is_empty() as u32,answer.is_some() as u32,n.index,n.generation]);"),
]

if __name__ == "__main__":
    print(collect())
