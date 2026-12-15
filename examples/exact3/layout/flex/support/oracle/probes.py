from geo import wrap
def wire(body,replace,base):
    body+="\n"+(base/"adapter/probes.rs").read_text()
    width="simple_max_content_width"
    percent="reads_incoming_percent"
    if replace:
        body=replace(body,width,"""
let d=width_root(tree,node,depth);
let mut q=[0;12];let mut row=[0;21];
loop{
    flex_k::fx_s_width(&d,&row,&mut q).unwrap();
    let answer=match q[0]{
        0=>return None,
        1=>return Some(u(q[1])),
        2=>tree.leaf_source(node).flatten().and_then(|s|measure_leaf_cached(tree,node,s.as_ref(),env,[None;2],leaf_memos)).map(|m|m.1),
        3=>{row=width_child(tree.style(tree.children(node)[q[2] as usize]));continue;},
        4=>simple_max_content_width(tree,tree.children(node)[q[2] as usize],env,leaf_memos,depth-1),
        _=>unreachable!()
    };
    row[19]=answer.is_some() as u32;row[20]=raw(answer);
}""")
        return replace(body,percent,"""
for &ch in tree.children(node){
    match flex_k::fx_s_percent(&percent_child(tree,ch,axis,depth)).unwrap(){
        0=>{},
        1=>return true,
        2=>if reads_incoming_percent(tree,ch,axis,depth-1){return true;},
        _=>unreachable!()
    }
}
false""")
    a=body.index("pub(super) fn "+width)
    b=body.index("\n}",a)+2
    s=body[a:b]
    s=s.replace("let cs = tree.style(ch);","let cs = tree.style(ch);trace.extend(width_child(cs));")
    s=s.replace("let src = tree.leaf_source(node)","trace.extend([0;21]);let src = tree.leaf_source(node)")
    s=s.replace("return Some(clamp(max_w + edges));","let j=trace.len()-2;trace[j]=1;trace[j+1]=max_w.raw() as u32;return Some(clamp(max_w + edges));")
    old="let cw = simple_max_content_width(tree, ch, env, leaf_memos, depth - 1)?;"
    assert s.count(old)==1
    s=s.replace(old,"""let cw=simple_max_content_width(tree,ch,env,leaf_memos,depth-1);
let j=trace.len()-2;trace[j]=cw.is_some() as u32;trace[j+1]=raw(cw);let cw=cw?;""")
    s=wrap(s,width,0,"let mut trace=width_root(tree,node,depth);let n=trace.len() as u32;","save_s(32,&trace,&[n,answer.is_some() as u32,raw(answer)]);")
    body=body[:a]+s+body[b:]
    a=body.index("pub(super) fn "+percent)
    b=body.index("\n}",a)+2
    s=body[a:b].replace("let d = tree.deps(ch);","trace.extend(percent_child(tree,ch,axis,depth));let d = tree.deps(ch);")
    s=s.replace("|| reads_incoming_percent(tree, ch, axis, depth - 1)", "|| {let z=reads_incoming_percent(tree,ch,axis,depth-1);*trace.last_mut().unwrap()=z as u32;z}")
    s=wrap(s,percent,0,"let mut trace=vec![];","save_s(33,&trace,&[answer as u32]);")
    return body[:a]+s+body[b:]
