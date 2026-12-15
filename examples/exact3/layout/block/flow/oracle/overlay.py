"""Instrument stock flow at its inputs, external calls and return sites."""
from pathlib import Path
import re
here=Path(__file__).resolve().parent

def read(name):
    return (here/(name+".rs")).read_text()

def recorded(src):
    for name,args,result in [
        ("requests_alignment","align_args(0,child,parent)","v as u32"),
        ("block_justify","align_args(1,child,parent)","justify_tag(v)"),
        ("positioned_justify","align_args(2,child,parent)","v.map_or(0,|a|1+a as u32)"),
        ("aligned","aligned_args(s,text,justify)","v as u32")]:
        i=src.index("{",src.index("fn "+name+"("))+1
        j=src.index("\n}",i)
        src=src[:i]+"let v=(||{"+src[i:j]+"})();record_packet(&"+args+",&["+result+"]);v"+src[j:]
    src=src.replace("spare| match justify {","spare| {let v=match justify {").replace(
        "Justify::Start => start,\n    },","Justify::Start => start,\n    };record_packet(&offset_args((justify,safe),start,spare),&[v.raw() as u32]);v},")
    i=src.index("impl Child {")
    prefix,body=src[:i],src[i:]
    def sub(old,new,n=1):
        nonlocal body
        assert body.count(old)==n,(old,body.count(old))
        body=body.replace(old,new)
    sub("let bfc = separate(s)", """let mut t=Turn::inputs(f,s,parent_style,&space,m,justify);
        t.separate=separate(s);
        let bfc = t.separate""")
    sub("|| ctx.tree.has_measured_leaf(node)","|| {t.measured_leaf=ctx.tree.has_measured_leaf(node);t.measured_leaf}")
    sub("&& aligned(s, ctx.tree.text_style(node), justify);","&& {t.is_aligned=aligned(s, ctx.tree.text_style(node), justify);t.is_aligned};")
    sub("let width = metrics.size[0];","t.metrics(&metrics);let width = metrics.size[0];")
    sub("Ok(Self {","let value=Self {")
    sub("justify,\n        })","""justify,
        };
        let mut a=t;
        a.child(&value);a.metric_request=need_metrics && !orthogonal;
        record_packet(&t.pack(),&a.pack());
        Ok(value)""")
    sub("fn answer(&mut self,","fn answer(&mut self,t:&mut Turn,a:&mut Turn,")
    sub("let style = ctx.tree.style(self.node);","""t.fragment(frag_size,frag_bfc_block_offset,frag_exclusions_out,frag_self_collapsing,frag_proof,frag_end_margin_strut);
        let style = ctx.tree.style(self.node);""")
    sub("let bottom = y + outer_height.max(U::from_raw(1));","let bottom = y + outer_height.max(U::from_raw(1));a.query(y,bottom);",2)
    for x,y in [("bl","br"),("l","r")]:
        old=f"let [{x}, {y}] = bands.edges(y, bottom);"
        sub(old,old+f"t.edges({x},{y});")
    body,n=re.subn(r"bands\s*\.next_bottom\(y\)",r"{a.next_request=true;t.end(bands.next_bottom(y))}",body)
    assert n==2
    body,n=re.subn(r"ctx.tree.children\(self.node\).is_empty\(\)\s*&& ctx.tree.text\(self.node\).is_empty\(\)\s*&& !ctx.tree.has_measured_leaf\(self.node\)",r"{a.ask_empty=true;t.empty(ctx,self.node)}",body)
    assert n==2
    sub("self.space.bfc_offset =","a.set_origin=true;self.space.bfc_offset =")
    sub("let shift = match relative_offset","a.ask_shift=true;let shift = match relative_offset")
    sub("Err(error) => return error.into(),","Err(error) => {t.bad_shift=true;return error.into()},")
    sub("visual = translate(p,","t.dx=shift.x.raw();t.dy=shift.y.raw();visual = translate(p,")
    sub("f.place(ctx, id, visual);","""a.place=true;a.vx=visual.x.raw();a.vy=visual.y.raw();a.px=p.x.raw();a.py=p.y.raw();
        a.scroll_request=!parent_writing.mode.is_vertical();a.scroll_trim=!parent_writing.mode.is_vertical() && frag_self_collapsing && !self.float;
        f.place(ctx, id, visual);""")
    sub("if f.independent {","if f.independent {a.check_resume=true;")
    sub("f.baseline(","a.baseline=true;f.baseline(")
    sub("let [min, max] = self.inline_limits;","t.min_content=v.min_content.raw();t.max_content=v.max_content.raw();let [min, max] = self.inline_limits;")
    sub("self.space.available[0] =","a.set_offer=true;self.space.available[0] =",2)
    sub("self.space.fixed[0] =","a.set_inline=true;self.space.fixed[0] =")
    sub("self.space.fixed[1] =","a.set_block=true;self.space.fixed[1] =",2)
    sub("self.space.exclusions = f.exclusion_id(ctx);","a.share=true;a.get_ex=true;self.space.exclusions = f.exclusion_id(ctx);")
    sub("self.space.exclusions = if empty_leaf {","a.share=true;a.get_ex=!empty_leaf;a.reset_ex=empty_leaf;self.space.exclusions = if empty_leaf {")
    sub("return self.answer(f, ctx)","return self.answer(&mut t,&mut a,f, ctx)")
    i=body.index("let parent_writing = ctx.tree.style(ctx.node).writing;",body.index("pub fn step("))
    j=body.index("let orthogonal",i)
    k=body.rindex("FrameStep::Continue")
    body=body[:i]+"""let parent=ctx.tree.style(ctx.node);
        let parent_writing=parent.writing;
        let mut t=Turn::start(self,f,s,parent);
        let mut a=t;
        let result=(||{
        """+body[j:k]+"""FrameStep::Continue})();
        a.finish(&t,self,f,&result);
        let mut after=a.pack();
        for ((w,old),updated) in after.iter_mut().zip(audit_initial.pack()).zip(t.pack()) {
            if updated!=old {assert_eq!(*w,old);*w=updated;}
        }
        record_packet(&t.pack(),&after);
        result
    }
}
"""
    return prefix+body.replace("let mut a=t;\n        let result","let audit_initial=t;let mut a=t;\n        let result")+read("record")

def install(work,record,extra=False):
    path=work/"layout/block/src/flow.rs"
    src=path.read_text().replace("enum Stage {","#[derive(Clone, Copy)]\nenum Stage {")
    tests=src[src.index("#[cfg(all(test, debug_assertions))]"):]
    src=src[:-len(tests)]
    common="".join(read("adapter/"+name) for name in ("align","turn","projection"))
    if record:
        body=recorded(src)
    else:
        common=common.replace("f.justify.is_some()", "f.justify!=0")
        body=src[:src.index("/// The inline alignment rules")]+read("adapter/table")+read("adapter/child")
    path.write_text(body+common+tests+(read("extra") if extra else ""))
    assert tests in path.read_text()
    relative=read("adapter/relative")
    if record:
        import runpy
        geo=here.parent.parent/"geometry/oracle"
        runpy.run_path(str(geo/"metric_overlay.py"))["expose"](work)
        with (path.parent/"geometry.rs").open("a") as stream:
            stream.write((geo/"adapter/sizing.rs").read_text())
        relative=relative[:relative.index("    let mut dst")]+read("relative_record")
    for name in ("flow","line_output","simple_inline"):
        source=path.parent/(name+".rs")
        source.write_text(source.read_text().replace("relative_offset(","crate::flow::flow_relative("))
    path.write_text(path.read_text()+relative)
