from geo import wrap
import re
def wire(body,replace):
    if replace:
        body=replace(body,"can_simple_flex_subtree","s_check(scan_children(tree,arena,node,tree.style(node),tree.children(node),None,None,depth,allowed,false)[0])")
        return replace(body,"validate_flex_children","""
let q=scan_children(tree,arena,node,s,kids,Some(a),prev,depth,allowed,validated);
if q[0]!=0{return None;}
Some(((q[7]!=0).then(||kids[(q[7]-1) as usize]),q[3] as usize,q[4] as usize))""")
    def visit(m):
        return "match {let t="+m[1]+";*trace.last_mut().unwrap()=s_tag(t);t} {"
    for op,name in [(23,"can_simple_flex_subtree"),(24,"validate_flex_children")]:
        a=body.index("pub(super) fn "+name+"(")
        b=body.index("\n}",a)+2
        s=body[a:b].replace("let cs = cinfo.style;","let cs = cinfo.style; trace.extend(scan_row(cs));")
        s=re.sub(r"match ((?:abs_child_is_simple|child_is_simple(?:_inner)?)\([^)]*\))\s*\{",visit,s)
        s=s.replace("if !container_is_simple(tree, node, s) {","trace[7]=container_is_simple(tree,node,s) as u32;if trace[7]==0 {")
        for bit,value in [(1,"false"),(2,"true")]:
            key=f"arena.set_natural_flag(node, g, SIMPLE_FLEX_SLOT, {value});"
            s=s.replace(key,"write="+str(bit)+";"+key)
        if op==23:
            pre="tree.style(node),tree.children(node),depth,false"
            post="save_s(23,&trace,&[s_tag(answer),write]);"
        else:
            pre="s,kids,depth,validated"
            post="""let mut q=[0,write,0,0,0];
if let Some((sole,flow,abs))=answer{
    q[0]=1;q[2]=flow as u32;q[3]=abs as u32;
    q[4]=sole.map_or(0,|n|1+kids.iter().position(|&x|x==n).unwrap() as u32);
}
save_s(24,&trace,&q);"""
        s=wrap(s,name,0,"let mut write=0;let mut trace=scan_header(tree,arena,node,"+pre+");",post)
        body=body[:a]+s+body[b:]
    return body
