from rules import change
from geo import wrap

def wire(body,replace,base,src):
    geo=src/"geometry.rs"
    geo.write_text(geo.read_text().replace("\nfn container_words(","\npub(crate) fn container_words("))
    body+="\n"+(base/"adapter/header.rs").read_text()
    name="try_patch_prev_flex_inner"
    if replace:
        body=replace(body,name,(base/"adapter/head.rs").read_text())
        return replace(body,"try_patch_prev_flex","""
let mark=cold.obs_mark();
let r=try_patch_prev_flex_inner(node,s,space,key,info,kids,pf,provisional,ctx,cold,budget,depth);
if flex_k::fx_p_rollback(r.is_some()).unwrap(){cold.truncate_obs(mark);}
r""")
    i=body.index("fn "+name+"(")
    j=body.index("\n}",i)+2
    s=change(body[i:j],"        if !clean {","""        save_p(10,&p_identity(ctx,cold,ch,p.fragment),&[clean as u32]);
        trace.push(clean as u32);
        if !clean {""")
    s=change(s,"        cold.mark_transient_decline();","        q[0]=2;cold.mark_transient_decline();")
    s=change(s,"    if is_col {\n        patch_column_flex(","""    q[0]=if is_col{3}else{4};
    q[2]=dirty_len as u32;
    for i in 0..4{q[3+i]=dirty[i] as u32;}
    q[7]=m.a as u32;
    q[8..12].copy_from_slice(&m.c_pad.map(|v|v.raw() as u32));
    q[12..14].copy_from_slice(&m.c_edges.map(|v|v.raw() as u32));
    q[14..].copy_from_slice(&[target_w.raw() as u32,raw(m.c_inner[0]),m.c_min[0].raw() as u32,raw(m.c_max[0]),m.c_max[0].is_some() as u32,prev_serial.is_some() as u32,key.is_some() as u32]);
    if is_col {
        patch_column_flex(""")
    s=wrap(s,name,0,"""let mut trace=p_header(node,s,space,key.is_some(),info,kids.len(),pf,provisional,ctx,cold,budget);
let mut q=[0;21];q[1]=trace.len() as u32;""","save_p(9,&trace,&q);")
    body=body[:i]+s+body[j:]
    body=change(body,"cold.truncate_obs(obs_mark);","rolled=true;cold.truncate_obs(obs_mark);")
    return wrap(body,"try_patch_prev_flex",0,"let mut rolled=false;","save_p(11,&[answer.is_some() as u32],&[rolled as u32]);")
