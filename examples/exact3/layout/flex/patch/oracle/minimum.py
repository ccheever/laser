from geo import wrap
from rules import change

def wire(body,replace,base):
    code=(base.parents[1]/"support/oracle/adapter/probes.rs").read_text().split("fn percent_child")[0]
    body+="\n"+code.replace("s_lengths(&s.margin)","core::array::from_fn::<_,16,_>(|i|len_words(s.margin[i/4])[i%4])")
    basis="auto_min_for_opt_base"
    width="simple_min_content_width"
    pre="""let mut d=[a as u32,base.raw() as u32,edges[0].raw() as u32,edges[1].raw() as u32,
        size[0].is_some() as u32,raw(size[0]),max[0].is_some() as u32,raw(max[0]),cross_known.is_some() as u32,
        raw(cross_known),leaf_src.is_some() as u32,depth as u32,0,0];"""
    if replace:
        body=replace(body,basis,pre+"""
let mut q=[0;5];
loop{
    flex_k::fx_p_min(&d,&mut q).unwrap();
    let r=match q[0]{
        0=>return None,
        1=>return Some(u(q[1])),
        2=>measure_leaf_cached(tree,ch,leaf_src.unwrap(),env,[None,(q[2]!=0).then_some(u(q[3]))],memos).map(|v|v.0),
        3=>simple_min_content_width(tree,ch,env,memos,q[4] as u8),
        _=>unreachable!()
    };
    d[12]=if r.is_some(){1}else{2};d[13]=raw(r);
}""")
        return replace(body,width,"""
let d=width_root(tree,node,depth);
let mut q=[0;6];let mut r=[0;21];
loop{
    flex_k::fx_p_width(&d,&r,&mut q).unwrap();
    let result=match q[0]{
        0=>return None,
        1=>return Some(u(q[1])),
        2=>tree.leaf_source(node).flatten().and_then(|s|measure_leaf_cached(tree,node,s.as_ref(),env,[None;2],memos)).map(|v|v.0),
        3=>{r=width_child(tree.style(tree.children(node)[q[2] as usize]));continue;}
        4=>simple_min_content_width(tree,tree.children(node)[q[2] as usize],env,memos,depth-1),
        _=>unreachable!()
    };
    r[19]=result.is_some() as u32;r[20]=raw(result);
}""")
    body=change(body,"let (min_w, _, _, _) = measure_leaf_cached(tree, ch, src, env, [None, known_b], memos)?;","""
let r=measure_leaf_cached(tree,ch,src,env,[None,known_b],memos);
q[2]=2;q[3]=known_b.is_some() as u32;q[4]=raw(known_b);
d[12]=if r.is_some(){1}else{2};d[13]=raw(r.map(|v|v.0));
let (min_w,_,_,_)=r?;""")
    body=change(body,"let min_w = simple_min_content_width(tree, ch, env, memos, depth)?;","""
let r=simple_min_content_width(tree,ch,env,memos,depth);
q[2]=3;q[5]=depth as u32;d[12]=if r.is_some(){1}else{2};d[13]=raw(r);
let min_w=r?;""")
    body=wrap(body,basis,0,pre+"let mut q=[0;6];","q[0]=answer.is_some() as u32;q[1]=raw(answer);save_p(7,&d,&q);")
    i=body.index("fn "+width+"(")
    j=body.index("\n}",i)+2
    s=change(body[i:j],"let cs = tree.style(ch);","let cs = tree.style(ch);trace.extend(width_child(cs));")
    s=change(s,"let src = tree.leaf_source(node)","trace.extend([0;21]);let src = tree.leaf_source(node)")
    s=change(s,"return Some(min_w + edges_x);","let j=trace.len()-2;trace[j]=1;trace[j+1]=min_w.raw() as u32;return Some(min_w + edges_x);")
    s=change(s,"let cw = simple_min_content_width(tree, ch, env, memos, depth - 1)?;","""let cw=simple_min_content_width(tree,ch,env,memos,depth-1);
let j=trace.len()-2;trace[j]=cw.is_some() as u32;trace[j+1]=raw(cw);let cw=cw?;""")
    s=wrap(s,width,0,"let mut trace=width_root(tree,node,depth);let n=trace.len() as u32;","save_p(8,&trace,&[n,answer.is_some() as u32,raw(answer)]);")
    return body[:i]+s+body[j:]
