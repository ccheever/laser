from pathlib import Path

here=Path(__file__).resolve().parent
def read(n):return (here/(n+".rs")).read_text()
def one(s,a,b):
    assert s.count(a)==1,(a,s.count(a))
    return s.replace(a,b)
def wrap(s,name,before,after,indent=4):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n"+" "*indent+"}",i)
    return s[:i]+before+"let result=(||{"+s[i:j]+"})();"+after+"result"+s[j:]
def button(s):
    s=wrap(s,"configure_button_content","let r=config_row(style);","""if result.is_ok(){
        observe(&r,&[1,if style.align_content==AlignContent::Center&&matches!(style.display,Display::Block|Display::InlineBlock){style.align_content as u32}else{0},ct_leaf(style.leaf_sizing)])
    }else{observe(&r,&[])}""",0)
    s=wrap(s,"button_fits","","observe(&fit_row(style,parent),&[result as u32]);",0)
    s=wrap(s,"new","let row=first_row(kind,fits);","observe(&row,&[matches!(result.pass,Pass::Measure(_)) as u32]);")
    s=wrap(s,"fitted","","""let row=fitted_row(&self.kind,&self.widths);
        let v=ct_space(&result).and_then(|s|s.fixed[0]).map(|p|p.0);
        if row[2]!=0&&row[4]!=0{observe(&row,&[v.is_some() as u32,ct_optional(v)])}else{observe(&row,&[])}""")
    s=one(s,"if !self.checked {","""observe(&[5,self.checked as u32,self.allow_clamped_labels as u32],&[if self.checked{0}else if self.allow_clamped_labels{2}else{1}]);
        if !self.checked {""")
    s=one(s,"if let Pass::Measure(available) = self.pass {","""let row=button_row(&self.pass,&self.kind,&ctx.arena.get(id));
        if let Pass::Measure(available) = self.pass {""")
    s=one(s,"self.pass = Pass::Measure(Available::MinContent);","observe(&row,&[1]);self.pass = Pass::Measure(Available::MinContent);")
    s=one(s,"self.pass = Pass::Final;","observe(&row,&[2]);self.pass = Pass::Final;")
    s=one(s,"return FrameStep::Finish(FrameAnswer::Layout(id));","observe(&row,&[]);return FrameStep::Finish(FrameAnswer::Layout(id));")
    return one(s,"let answer = ctx.arena.insert(button);","observe(&row,&[3,ct_optional(button.baselines.last)]);let answer = ctx.arena.insert(button);")

def scope(s):
    s=one(s,"if !has_label && !button.establishes_columns() {","""let initial=owner_row(button,has_label);
    if !has_label && !button.establishes_columns() {
        observe(&initial,&[0,0,(initial[8]==1&&initial[9]==1) as u32,(initial[8]==0&&initial[9]==0) as u32]);""")
    s=one(s,"let mut baseline_item = None;","""let auto=button.size==[LengthValue::Auto;2];
    observe(&initial,&[1,shifted_control as u32,(initial[8]==1&&initial[9]==1) as u32,auto as u32]);
    let state=|cols:bool,items:bool,scroll:bool,outer:Option<bool>|[cols as u32,items as u32,scroll as u32,outer.map_or(0,|x|1+x as u32)];
    let mut baseline_item = None;""")
    s=one(s,"if shifted_control {","""let row=ancestor_row(tree,owner,node,s,shifted_control,parent,baseline_item,
            state(columns,parent_item,scrolling_item,outer_button),auto);
        if shifted_control {""")
    s=one(s,"                return Err(LayoutRefusal::UnsupportedFragmentation(","                observe(&row,&[1,0]);return Err(LayoutRefusal::UnsupportedFragmentation(")
    s=one(s,"    }\n    if button.establishes_columns()","""        let [a,b,c,d]=state(columns,parent_item,scrolling_item,outer_button);
        observe(&row,&[0,(Some(node)==parent&&baseline_item.is_some()) as u32,a,b,c,d]);
    }
    let row=descend_row(button,&initial,state(columns,parent_item,scrolling_item,outer_button),(initial[8]==1&&initial[9]==1) as u32);
    if button.establishes_columns()""")
    s=one(s,"if button.establishes_columns() && (columns || parent_item) {","if button.establishes_columns() && (columns || parent_item) {observe(&row,&[1]);")
    s=one(s,"if !has_label {","if !has_label {observe(&row,&[]);")
    s=one(s,"    while let Some((parent, index, compound, fragmented))","""    observe(&row,&[2,fixed as u32,stack[0].2 as u32,stack[0].3 as u32]);
    while let Some((parent, index, compound, fragmented))""")
    s=one(s,"let style = read(node);","""let style = read(node);
        let row=label_row(tree,node,style,button,tree.style(*parent).display,*parent==owner,tier2_labels,fixed,*compound,*fragmented);""")
    s=one(s,"LeafSizing::Button {\n            continue;","LeafSizing::Button {observe(&row,&[]);continue;")
    s=one(s,"\n                continue;\n","\n                observe(&row,&[]);continue;\n")
    s=one(s,'            return Err(LayoutRefusal::UnsupportedFragmentation(\n                "button label','            observe(&row,&[1]);return Err(LayoutRefusal::UnsupportedFragmentation(\n                "button label')
    return one(s,"stack.push(next);","observe(&row,&[2,next.2 as u32,next.3 as u32]);stack.push(next);")

def clamp(s):
    s=wrap(s,"with_line_limit","let row=limit_row(kind,lines);","observe(&row,&[result.lines.map_or(0,NonZeroU32::get)]);")
    s=wrap(s,"give_size","""let v=self.sizes.0.borrow().get(&question.node).copied();
        let row=[12,ct_tag(&question.kind),v.is_some() as u32,ct_optional(v)];""","""if v.is_some(){
        let h=ct_space(&question.kind).and_then(|s|s.fixed[1]).map(|f|f.0);observe(&row,&[h.is_some() as u32,ct_optional(h)])
        }else{observe(&row,&[])}""")
    s=wrap(s,"leading_image_space","let row=image_row(ctx,block,line);","observe(&row,&[result.is_some() as u32,ct_optional(result)]);",0)
    s=one(s,"let (top, height) = (line.origin.y, line.height);","""let row=line_row(level,line,limit,*remaining,*mixed_line);
                let (top,height)=(line.origin.y,line.height);""")
    s=one(s,"if limit.is_some_and(|limit| top >= limit) {","if limit.is_some_and(|limit| top >= limit) {observe(&row,&[]);")
    s=one(s,"            }\n        })\n    }\n\n    fn step","""                let mixed=if atomic&&row[11]==0&&*remaining==0&&row[15]==0{3}else{mix_tag(*mixed_line)};
                observe(&row,&[1,level.at as u32,level.in_run as u32,level.past as u32,*remaining as u32,(*remaining>>32) as u32,level.end.is_some() as u32,ct_optional(level.end),mixed]);
            }
        })
    }

    fn step""")
    s=one(s,"let nested = self.stack.len() > 1;","let row=close_row(ctx.tree,&done,&self.stack);let nested = self.stack.len() > 1;")
    s=one(s,"return Ok(Found::Done(done.end));","observe(&row,&[1]);return Ok(Found::Done(done.end));")
    s=one(s,"if nested {","if nested {observe(&row,&[2]);")
    s=one(s,'return Err(LayoutRefusal::UnlinkedSolver("line-clamp-path-limits"))','observe(&row,&[3]);return Err(LayoutRefusal::UnlinkedSolver("line-clamp-path-limits"))')
    s=one(s,"parent.end.get_or_insert(parent.entered + size);\n            }","parent.end.get_or_insert(parent.entered + size);observe(&row,&[4,ct_raw(size),ct_optional(parent.end)]);}else{observe(&row,&[])}")
    s=one(s,"if matches!(self.pass, Pass::Ellipsis { .. }) {","""let tag=pass_tag(&self.pass);observe(&[18,tag],&[match tag{1|2=>tag,_=>0}]);
        if matches!(self.pass, Pass::Ellipsis { .. }) {""")
    s=one(s,"if let [Ok(run)] = ctx.shaping {","let glyphs=glyph_row(ctx,room);if let [Ok(run)] = ctx.shaping {")
    s=one(s,"return self.apply_size(ctx, natural, end, search);","observe(&glyphs,&[1]);return self.apply_size(ctx, natural, end, search);")
    s=one(s,"            ctx.arena.release(natural);","            observe(&glyphs,&[]);ctx.arena.release(natural);")
    s=one(s,"let (Some(end), true) = (end, search.remaining < 0) else {","""let row=finish_row(&self.kind,end,&search,ctx.tree.epoch(ctx.node).0);
        let (Some(end),true)=(end,search.remaining<0) else{observe(&row,&[]);""")
    s=one(s,"(MixedLine::Absent, _) => self.apply_size(ctx, id, end, search),","(MixedLine::Absent,_)=>{observe(&row,&[1]);self.apply_size(ctx,id,end,search)},")
    s=one(s,"let mark =","observe(&row,&[2,revision as u32,(revision>>32) as u32]);let mark =")
    s=one(s,"_ => {\n                ctx.arena.release(id);","_=>{observe(&row,&[3]);ctx.arena.release(id);")
    s=one(s,"drop(natural);","observe(&apply_row(&natural,end,[min,max]),&[ct_raw(size)]);drop(natural);")
    return one(s,"fn forget(&mut self) {","""fn forget(&mut self) {
        let tag=pass_tag(&self.pass);observe(&[21,tag],&[match tag{0=>0,3=>2,_=>1}]);""")

def install(work,record,extra=False):
    base=work/"layout/block/src"
    for file,fn,key in [("button",button,"button"),("button_scope",scope,"scope"),("clamp",clamp,"clamp")]:
        p=base/(file+".rs")
        s=p.read_text()
        if record:
            s=fn(s)+read("record")
            if extra and key=="button":s+=read("extra")
        else:
            end=s[s.index("#[cfg(test)]"):] if key=="scope" else ""
            s=read("adapter/"+key)+read("adapter/call").replace("ct_call",key+"_call")+end
        p.write_text(s+"\n"+read("adapter/common")+read("adapter/"+key+"_pack"))
