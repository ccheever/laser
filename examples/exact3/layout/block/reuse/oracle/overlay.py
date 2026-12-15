from pathlib import Path
here=Path(__file__).resolve().parent
def read(name):return (here/(name+".rs")).read_text()
def wrap(s,name,before,after):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n}",i)
    return s[:i]+before+"let result=(||{"+s[i:j]+"})();"+after+"result"+s[j:]
def boolean(s,name,row):
    return wrap(s,name,"","trace(&["+row+"],&[result as u32]);" if not row.startswith("&") else "trace("+row+",&[result as u32]);")
def once(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)
def install(work,record,extra=False):
    src=work/"layout/block/src"
    r,s,p,lib=[src/(n+".rs") for n in ("resume","simple_inline","simple_inline/patch","lib")]
    x,y,z,l=[f.read_text() for f in (r,s,p,lib)]
    for name,tag in (("block_factory_with_measured_leaves",1),("block_factory_without_inline",2)):
        begin=l.index("{",l.index("fn "+name+"("))+1
        end=l.index("\n}",begin)
        args=f"&[9,{tag},crate::resume::kind(kind)]"
        if record:
            body=f"crate::resume::trace({args},&[{tag}]);"+l[begin:end]
        else:
            body="match crate::resume::reuse("+args+")[0]{1=>Ok(Box::new(MeasuredBlockFrame::new(kind))),2=>Ok(Box::new(BlockFrame::without_inline(kind))),_=>unreachable!()}"
        l=l[:begin]+body+l[end:]
    lib.write_text(l)
    if record:
        x=boolean(x,"plain_align","0,grid(a)")
        x=boolean(x,"container","&container_row(metrics,s,space,separate)")
        x=boolean(x,"child_style_ok","&style_row(2,s)")
        x=boolean(x,"child_placed_ok","&placed_row(f,cs,m,x,inner_w,left)")
        y=boolean(y,"plain_align","0,grid(a)")
        y=boolean(y,"simple_pos","4,s.position as u32")
        y=boolean(y,"child_solver_for","5,cs.display as u32")
        y=boolean(y,"reusable_child_style_ok","&info_row(6,info,0,false,false,false)")
        y=wrap(y,"include_overflow","let input=rect_row(*acc,r,offset);","trace(&input,&[w(acc.x),w(acc.y),w(acc.width),w(acc.height)]);")
        y=once(y,"tree.text_style(ch).properties.is_some()","{input[30]=tree.text_style(ch).properties.is_some() as u32;input[30]!=0}")
        y=once(y,"src.natural_block_is_final()","{input[31]=src.natural_block_is_final() as u32;input[31]!=0}")
        y=wrap(y,"simple_child_ok","let mut input=info_row(7,info,depth,allow_flex,allow_grid,allow_leaf);","trace(&input,&[result as u32]);")
        y=once(y,"if ctx.provisional.is_some() || !cold.has_builtin(Solver::Block) || cold.is_declined(ctx.node) {",
          """let input=[10,ctx.provisional.is_some() as u32,cold.has_builtin(Solver::Block) as u32,cold.is_declined(ctx.node) as u32,kind_tag(kind)];
          if ctx.provisional.is_some() || !cold.has_builtin(Solver::Block) || cold.is_declined(ctx.node) {trace(&input,&[0]);""")
        y=once(y,"= kind else {","= kind else {trace(&input,&[0]);")
        y=once(y,"let id = try_answer_cold_block_inner(ctx.node","trace(&input,&[1]);let id = try_answer_cold_block_inner(ctx.node")
        y=once(y,"if cold.prev.is_none() &&","let pre=pre_row(cold.prev.is_some(),budget,depth,sp);if cold.prev.is_none() &&")
        y=once(y,"* 7 {","* 7 {trace(&pre,&[2]);")
        y=once(y,"|| sp.writing != Writing::default()\n    {","|| sp.writing != Writing::default()\n    {trace(&pre,&[0]);")
        y=once(y,"let info = tree.node_info(node);","trace(&pre,&[1]);let info = tree.node_info(node);let mut parent=parent_row(&info,sp,false);")
        y=once(y,"|| tree.text_style(node).properties.is_some()\n    {","|| {parent[30]=tree.text_style(node).properties.is_some() as u32;parent[30]!=0}\n    {trace(&parent,&[0]);")
        y=once(y,"&& s.size[0] == LengthValue::Auto\n    {","&& s.size[0] == LengthValue::Auto\n    {trace(&parent,&[0]);")
        y=once(y,"if kids.is_empty() {","pass(&parent,!kids.is_empty());if kids.is_empty() {")
        y=once(y,"if budget.remaining < needed {","trace(&[13,kids.len() as u32,budget.remaining],&[needed,(budget.remaining>=needed) as u32]);if budget.remaining < needed {")
        y=once(y,"if abs_kids > 0 {","trace(&[15,abs_kids as u32,visible_kids as u32,s.position as u32],&[if abs_kids==0{1}else if visible_kids==0 && s.position!=Position::Static{2}else{0}]);if abs_kids > 0 {")
        y=once(y,"let strut = margin(pending, m.top);","let prep=prep_row(pending,m,cursor,inner_w,super::separate(cs),cinfo.has_leaf);let strut = margin(pending, m.top);")
        y=once(y,"let child_bfc = super::separate(cs) || is_leaf;","""let child_bfc = super::separate(cs) || is_leaf;
          let record_prep=|child_space:&ConstraintSpace| trace(&prep,&[w(strut.positive),w(strut.negative),w(base),w(avail_w),child_bfc as u32,(m.top>=Z && m.bottom>=Z) as u32,w(child_space.margin_strut.positive),w(child_space.margin_strut.negative)]);""")
        y=once(y,"let reused_prev = if cold.has_patched(ch) {\n            None\n        } else {\n            prev.and_then(|pf| {\n                ctx.arena.reuse_child_if_matches(\n                    pf,\n                    child_idx,", "record_prep(&child_space);let reused_prev = if cold.has_patched(ch) {\n            None\n        } else {\n            prev.and_then(|pf| {\n                ctx.arena.reuse_child_if_matches(\n                    pf,\n                    child_idx,")
        y=once(y,"let offset = if cs.position","""trace(&offset_row(metrics.start.x,m,base,strut,child_bfc,child_bfc_off,child_adjoins),&[w(flow_offset.x),w(flow_offset.y),w(lead)]);
        let offset = if cs.position""")
        y=once(y,"cursor = cursor.add_unit(offset_y - base).add_unit(child_size.height);","""let adv=advance_row(cursor,offset_y,base,child_size.height,child_end_strut,m.bottom,child_idx);
            cursor = cursor.add_unit(offset_y - base).add_unit(child_size.height);""")
        y=once(y,"pending = margin(child_end_strut, m.bottom);","pending = margin(child_end_strut, m.bottom);advanced(&adv,cursor,pending,vis_idx);")
        y=once(y,"let height = metrics.used(1, end_cursor","""trace(&[35,cursor.raw() as u32,(cursor.raw()>>32) as u32,w(pending.positive),w(pending.negative),separate as u32,metrics.can_collapse_end() as u32,adjoins as u32,w(metrics.start.y)],&[w(end_cursor.sub_unit(metrics.start.y).saturate_to_unit())]);
        let height = metrics.used(1, end_cursor""")
        x=once(x,"let height = metrics.used(1, end_cur","""trace(&finish_row(last.offset.y,last_h,last_end,last_m.bottom,metrics.start.y,last_sc),&[1,w(end_cur.sub_unit(metrics.start.y).saturate_to_unit())]);
        let height = metrics.used(1, end_cur""")
        z=once(z,"let clean = !cold.has_patched(ch)","""let input=ctx.arena.with(p.fragment,|f|dirty_row(first_dirty,last_dirty,i,cold.has_patched(ch),f.node,ch,f.key.1,tree.epoch(ch)));
        let clean = !cold.has_patched(ch)""")
        z=once(z,"if last_dirty - first_dirty.unwrap() >= 16 {","if last_dirty - first_dirty.unwrap() >= 16 {trace(&input,&[0]);")
        z=once(z,"    }\n    let first = first_dirty?;","""        trace(&input,&[1,first_dirty.is_some() as u32,first_dirty.unwrap_or(0) as u32,last_dirty as u32,i as u32+1]);
    }
    let first = first_dirty?;""")
        z=once(z,"if budget.remaining < needed {","trace(&[48,kids.len() as u32,first as u32,budget.remaining],&[needed,(budget.remaining>=needed) as u32]);if budget.remaining < needed {")
        y+="\nuse crate::resume::{*,kind as kind_tag};\n"
        z+="\nuse crate::resume::{trace,dirty_row};\n"
        x=x[x.index("const BASELINE_SCAN"):]
        x="use super::content_alignment;\n"+x+read("record")
        if extra:
            x+=read("extra")
            y+=read("simple_extra")
    else:
        x=x[x.index("pub(crate) enum ResumeStep"):x.index("fn has_edge_baselines")]+read("adapter/resume")+x[x.index("#[test]"):]
        y=read("adapter/simple")
        z=read("adapter/patch")
    r.write_text(read("adapter/pack")+x)
    s.write_text(y)
    p.write_text(z)
