from pathlib import Path
here=Path(__file__).resolve().parent
def frame(work,record):
    api=work/"layout/api/src/scroll.rs"
    with api.open("a") as f:
        f.write("\nimpl ScrollContent{pub fn lp_bounds(&self)->[i64;4]{self.bounds}}\n")
    p=work/"layout/block/src/position.rs"
    with (p.parent/"geometry.rs").open("a") as f:
        f.write("\nimpl Metrics{pub(crate) fn lp_max(&self)->[U;2]{self.max}}\n")
    common=(here/"adapter/frame_input.rs").read_text()
    if not record:
        p.write_text(common+(here/"adapter/frame.rs").read_text())
        return
    body=p.read_text()
    def sub(old,new):
        nonlocal body
        assert body.count(old)==1,(old,body.count(old))
        body=body.replace(old,new)
    sub("if !owner_vertical {","""let mut out=[0;32];out[0]=owner_vertical as u32;
        lb_native::record_packet(&vertical_args(ctx,None),&out);
        if !owner_vertical {""")
    sub("self.extras()\n                    .pending_oof\n                    .push_back(oof.forwarded(offset, &f, ctx.tree));","""let y=oof.forwarded(offset,&f,ctx.tree);
                let mut v=[0;32];v[0]=1;v[7]=y.containing_block.is_some() as u32;
                if let Some(c)=y.containing_block{v[1..7].copy_from_slice(&p_cb(c));}
                v[8]=unit_word(y.static_position.x);v[9]=unit_word(y.static_position.y);
                lb_native::record_packet(&vertical_args(ctx,Some((*oof,&f,offset))),&v);
                self.extras().pending_oof.push_back(y);""")
    sub("if self.extras().position.is_none() {","""let input=position_args(self,ctx);let mut v=[0;32];
        if self.extras().position.is_none() {""")
    sub("self.phase = Phase::Publish;","lb_native::record_packet(&input,&v);self.phase = Phase::Publish;")
    sub("self.extras().exported.push(e);","v[0]=1;lb_native::record_packet(&input,&v);self.extras().exported.push(e);")
    sub("match PositionedBox::new_with_clearance(","""v[0]=2;v[1..7].copy_from_slice(&p_cb(cb));
            if e.containing_block.is_none(){v[7..11].copy_from_slice(&p_sides(cl));}
            v[11]=e.containing_block.is_some() as u32;v[12]=(!self.applies(BlockRule::StaticPositionInContainingBlock)) as u32;
            lb_native::record_packet(&input,&v);
            match PositionedBox::new_with_clearance(""")
    sub("        match self.extras().position.as_mut()", "        if input[23]!=0 {v[0]=3;lb_native::record_packet(&input,&v);}\n        match self.extras().position.as_mut()")
    sub("if self.intrinsic() {","""let mut v=[0;32];
        if self.intrinsic() {
            let mut input=[0;65];input[0]=6;input[23]=1;v[0]=1;
            lb_native::record_packet(&input,&v);""")
    sub("let lines = if let Some(output)", """let mut input=publish_args(self,style);
        v[1]=unit_word(size.width);v[2]=unit_word(size.height);
        let lines = if let Some(output)""")
    sub("let Some(id) = output.publish(ctx.arena, budget) else {","""v[28]=1;let Some(id) = output.publish(ctx.arena, budget) else {
                v[0]=2;lb_native::record_packet(&input,&v);""")
    sub("self.lines = None;","input[25]=1;v[29]=1;self.lines = None;")
    sub("            self.exclusion_id(ctx)","            v[6]=1;self.exclusion_id(ctx)")
    sub("logical::rebuild_vertical_overflow_and_scroll(","{v[7]=1;logical::rebuild_vertical_overflow_and_scroll(")
    sub("ctx.tree,\n            )\n        } else {","ctx.tree,\n            )}\n        } else {")
    sub("if scroll.is_none() {","if scroll.is_none() {v[8]=1;")
    sub("let exported = self","""if v[7]==0 {if let Some(g)=scroll.as_deref(){v[13]=1;v[9..13].copy_from_slice(&p_rect(overflow));
            v[14..18].copy_from_slice(&p_rect(g.port));v[18..22].copy_from_slice(&p_rect(g.overflow));}}
        let exported = self""")
    sub("if let Some(l) = lines {","""ctx.arena.with(id,|frag|{
            v[3]=frag.self_collapsing as u32;v[4]=unit_word(frag.end_margin_strut.positive);v[5]=unit_word(frag.end_margin_strut.negative);
            v[22..26].copy_from_slice(&p_sides(frag.border));v[26]=unit_word(frag.bfc_block_offset.unwrap());v[27]=frag.proof as u32;
        });
        if let Some(l) = lines {""")
    sub("ex.root = Some(id);","v[0]=3;lb_native::record_packet(&input,&v);ex.root = Some(id);")
    sub("FrameStep::Finish(FrameAnswer::Layout(id))","v[0]=4;lb_native::record_packet(&input,&v);FrameStep::Finish(FrameAnswer::Layout(id))")
    p.write_text(body+common.replace("use super::*;",""))
