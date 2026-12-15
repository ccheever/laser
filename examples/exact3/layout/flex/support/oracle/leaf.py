from geo import wrap
import re
def wire(body,replace,base):
    body+="\n"+(base/"adapter/leaf.rs").read_text()
    name="measure_leaf_cross"
    if replace:
        return replace(body,name,"""
let mut d=leaf_input(it,a,col_max_content);
let mut q=[0;13];
flex_k::fx_s_leaf(&d,&mut q).unwrap();
if q[0]==2{
    let src=tree.leaf_source(it.node).flatten()?;
    let known=core::array::from_fn(|j|(q[10]&(1<<j)!=0).then_some(u(q[11+j])));
    leaf_result(&mut d,measure_leaf_cached(tree,it.node,src.as_ref(),env,known,leaf_memos));
    flex_k::fx_s_leaf(&d,&mut q).unwrap();
}
if q[0]!=1{return None;}
it.flags=q[1] as u8;
it.nat_w=u(q[2]);it.nat_h=u(q[3]);it.nat_block_cap=OptU(q[4] as i32);
it.nat_baseline=(q[5]!=0).then_some(u(q[6]));
it.cross_used=u(q[7]);it.baseline=(q[8]!=0).then_some(u(q[9]));
Some(())""")
    a=body.index("pub(super) fn measure_leaf_cross")
    b=body.index("\n}",a)+2
    s=body[a:b].replace("let src = tree.leaf_source","d[21]=2;let src = tree.leaf_source")
    def measure(m):
        return """{let known="""+m[1]+""";
q[10]=bits(known.map(|v|v.is_some()));q[11]=raw(known[0]);q[12]=raw(known[1]);
let value="""+m[0].replace(m[1],"known")+""";
leaf_result(&mut d,value);value}"""
    s,n=re.subn(r"measure_leaf_cached\(\s*tree,\s*it.node,\s*src.as_ref\(\),\s*env,\s*(\[[^\]]+\]),\s*leaf_memos,\s*\)",measure,s)
    assert n==3,n
    s=wrap(s,name,0,"let mut d=leaf_input(it,a,col_max_content);let mut q=[0;13];","""let post=leaf_input(it,a,col_max_content);
q[0]=answer.is_some() as u32;q[1..7].copy_from_slice(&post[10..16]);q[7..10].copy_from_slice(&post[18..21]);
save_s(31,&d,&q);""")
    return body[:a]+s+body[b:]
