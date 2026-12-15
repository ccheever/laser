from metric_overlay import expose,here

items=[
    ("clear_float_run","lb_clear_input(self,clear,dir)",""),
    ("record_intrinsic_float","lb_child_input(1,self,ctx,n,v)","match result {Ok(x)=>o[6]=lb_fw(x),Err(e)=>o[0]=lb_fd(e)}"),
    ("intrinsic_child_contribution","lb_child_input(2,self,ctx,n,v)","match result {Ok((x,y))=>o[7..10].copy_from_slice(&[x.min_content,x.max_content,y].map(lb_fw)),Err(e)=>o[0]=lb_fd(e)}"),
    ("record_intrinsic_child","lb_child_input(3,self,ctx,n,v)","if let Err(e)=result {o[0]=lb_fd(e);}"),
    ("try_answer_empty_block","lb_empty_input(kind,ctx,budget)",""),
]


def frame(work,record):
    p=work/"layout/block/src/geometry.rs"
    s=p.read_text()
    if record:
        expose(work)
        s+="\n"+(here/"adapter/sizing.rs").read_text()+(here/"adapter/values.rs").read_text()
    for op,(name,call,finish) in enumerate(items):
        start=s.index("{",s.index("fn "+name+"("))+1
        end=s.index("\n}" if op==4 else "\n    }",start)
        if record:
            body="let row="+call+";let result=(||{"+s[start:end]+"\n})();"
            if op==4:
                body=body.replace("let row=","let mut row=")
                for word,call in [(23,"ctx.tree.children(ctx.node)"),(24,"ctx.tree.text(ctx.node)")]:
                    expr="!"+call+".is_empty()"
                    observed="{let requested="+expr+";row["+str(4*word)+".."+str(4*word+4)+"].copy_from_slice(&(requested as u32).to_le_bytes());requested}"
                    assert body.count(expr)==1
                    body=body.replace(expr,observed)
                body+="lb_record_empty(row,ctx,budget,result);result"
            else:
                body+="let mut o=[0;25];o[1..6].copy_from_slice(&lb_run(self));"+finish+"lb_frame_record(row,o);result"
        else:
            body="let o=lb_frame_invoke("+call+");"
            if op==4: body="let o=lb_empty_invoke("+call+",ctx);"
            body+=["lb_write_run(self,o)","lb_write_run(self,o);lb_status(o[0]).map(|_|U::from_raw(o[6] as i32))",
                   "lb_unpack_contribution(o)","lb_write_run(self,o);lb_status(o[0])","lb_empty_reply(o,ctx,budget)"][op]
        s=s[:start]+body+s[end:]
    s+="\n"+(here/"adapter/frame_input.rs").read_text()
    s+=(here/("frame_record.rs" if record else "adapter/frame.rs")).read_text()
    p.write_text(s)
