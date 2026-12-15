from geo import wrap

def change(body,old,new):
    assert body.count(old)==1,(body.count(old),old)
    return body.replace(old,new)

def wire(body,replace,base):
    folder=base/"adapter"
    body+="\n"+(folder/"rules.rs").read_text()
    for op,name,args in [
        (0,"solver_for_display","p_input(&[d as u32])"),
        (1,"can_bookmark_flex_column","p_column(s,m,inner_main)"),
        (2,"flex_item_bookmark_ok","p_child(s,cs,child_overflow,offset,h,left,inner_w,child_proof)"),
        (5,"rect_fits_in_box","p_box(ov,off,size)")]:
        if replace:
            q=f"p_rule({op},&{args})[0]"
            body=replace(body,name,"p_solver("+q+")" if op==0 else q+"!=0")
        else:
            body=wrap(body,name,0,"",f"save_p({op},&{args},&[answer as u32]);")
    keep="p_keep(node,space,info,total_children,provisional,ctx,cold)"
    obs="p_observe(prev_keep_serial,a,b,single_line,c_inner,c_definite,it,child_id,ctx,cold)"
    if replace:
        body=replace(body,"flex_prev_keep_serial","let q=p_rule(3,&"+keep+");(q[0]!=0).then(||p_serial(q[1],q[2]))")
        body=replace(body,"record_flex_child_obs",(folder/"record.rs").read_text())
        body=replace(body,"resolve_flex_child_container",(folder/"resolve.rs").read_text())
        return body+"\n"+(folder/"linked.rs").read_text()
    body=wrap(body,"flex_prev_keep_serial",0,"","let x=answer.unwrap_or(0);save_p(3,&"+keep+",&[answer.is_some() as u32,x as u32,(x>>32) as u32]);")
    i=body.index("pub(super) fn record_flex_child_obs")
    j=body.index("\n}",i)+2
    s=change(body[i:j],"cold.record_obs(ColdObs {","let record=ColdObs {")
    s=change(s,"        intrinsic_sizes,\n    });","""        intrinsic_sizes,
    };
    result=[1,record.child_solver as u32,record.child_run.is_some() as u32,record.ineligible as u32,
        record.measure_unconstrained_block as u32,record.intrinsic_sizes.is_some() as u32,
        record.intrinsic_sizes.map_or(0,|x|x.min_content.raw() as u32),record.intrinsic_sizes.map_or(0,|x|x.max_content.raw() as u32)];
    cold.record_obs(record);""")
    body=body[:i]+wrap(s,"record_flex_child_obs",0,"let mut result=[0;8];","save_p(4,&"+obs+",&result);")+body[j:]
    i=body.index("pub(super) fn resolve_flex_child_container")
    j=body.index("\n}",i)+2
    s=change(body[i:j],"prev.and_then(|pf| {","prev.and_then(|pf| {d[4]=2;")
    s=change(s,"return Some(reused);","d[4]=1;return Some(reused);")
    s=change(s,"let csolver = solver_for_display(it.child_display);","let csolver = solver_for_display(it.child_display);d[5]=2;d[9]=csolver as u32;")
    s=change(s,"return Some(cached);","d[5]=1;return Some(cached);")
    s=change(s,"let id = solve_child_container(","d[6]=2;d[10]=prev.is_none() as u32;let id = solve_child_container(")
    s=change(s,"it.obs_serial = if cold.recording_obs()", "d[6]=1;d[7]=cold.last_serial() as u32;d[8]=(cold.last_serial()>>32) as u32;it.obs_serial = if cold.recording_obs()")
    s=wrap(s,"resolve_flex_child_container",0,"let mut d=p_resolve(it,prev,cold);d[11]=it.obs_serial as u32;d[12]=(it.obs_serial>>32) as u32;", """
    save_p(6,&d,&[answer.is_some() as u32,it.obs_reused_prev() as u32,it.obs_serial as u32,(it.obs_serial>>32) as u32]);""")
    return body[:i]+s+body[j:]
