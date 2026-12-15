from geo import wrap
def wire(body,ab,replace):
    args="s_children(tree,kids)"
    name="block_has_only_abs_children"
    if replace:body=replace(body,name,"flex_k::fx_s_only_abs(&"+args+").unwrap()")
    else:
        # Very long sibling lists use a separate list replay over windows.
        body=wrap(body,name,0,"","save_s(16,&"+args+",&[answer as u32]);")
    for op,(name,expr) in enumerate([
        ("container_is_simple","s_root(tree,node,s)"),
        ("root_container_is_simple","s_root(tree,node,s)"),
        ("nested_child_unsolvable","s_style(tree,cs,kids,a)")],17):
        if replace:body=replace(body,name,f"flex_k::fx_s_admit({op},&{expr}).unwrap()!=0")
        else:body=wrap(body,name,0,"",f"save_s({op},&{expr},&[answer as u32]);")
    args='super::support::s_child(tree,ch,cinfo,AlignItems::Stretch,0,depth,allowed,false)'
    name='abs_child_is_simple'
    child="s_child(tree,ch,cinfo,parent.align_items,a,depth,allowed,recurse_flex)"
    if replace:
        ab=replace(ab,name,"super::support::s_check(flex_k::fx_s_admit(20,&"+args+").unwrap())")
        body=replace(body,"child_is_simple_inner","let mut d="+child+""";
let mut tag=flex_k::fx_s_admit(21,&d).unwrap();
if tag==258{
    d[127]=s_tag(can_simple_flex_subtree(tree,arena,ch,depth-1,allowed));
    tag=flex_k::fx_s_admit(21,&d).unwrap();
}
s_check(tag)""")
    else:
        ab=wrap(ab,name,0,"","super::support::save_s(20,&"+args+",&[super::support::s_tag(answer)]);")
        before="match can_simple_flex_subtree(tree, arena, ch, depth - 1, allowed) {"
        assert body.count(before)==1
        body=body.replace(before,"let nested=can_simple_flex_subtree(tree,arena,ch,depth-1,allowed);input[127]=s_tag(nested);match nested {")
        body=wrap(body,"child_is_simple_inner",0,"let mut input="+child+";","save_s(21,&input,&[s_tag(answer)]);")
    return body,ab
