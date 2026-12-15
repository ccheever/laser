from pathlib import Path
here=Path(__file__).resolve().parent
def read(n):return (here/(n+".rs")).read_text()
def one(s,a,b):
    assert s.count(a)==1,(a,s.count(a))
    return s.replace(a,b)
def wrap(s,name,before,after,anchor="",indent=4):
    i=s.index("{",s.index("fn "+name+"(",s.index(anchor)))+1
    j=s.index("\n"+" "*indent+"}",i)
    return s[:i]+before+"let result=(||{"+s[i:j]+"})();"+after+"result"+s[j:]
def install(work,record,extra=False):
    import os,runpy
    if record or os.environ.get("LB_FRAME_DEPS")=="1":
        runpy.run_path(str(here/"dependency.py"))["install_dependency"](work,record)
    p=work/"layout/block/src/lib.rs"
    s=p.read_text()
    if record:
        s=wrap(s,"alignment_baseline","","ftrace(&base_args(display,baselines),&[result.is_some() as u32,fo(result)]);",indent=0)
        s=wrap(s,"new","let input=initial_args(kind);","""
            let mut d=[0;16];d[0]=qtag(&result.kind);d[1]=result.measured as u32;
            if d[0]==2{d[2]=result.space.fixed[1].is_some() as u32;d[3]=fo(result.space.fixed[1].map(|v|v.0));
                d[4]=result.space.ignore_own_size[0] as u32;d[5]=result.space.ignore_own_bounds[0] as u32;}
            ftrace(&input,&d);""","impl MeasuredBlockFrame")
        s=wrap(s,"scan_raw_text","let active=checkpoint.is_some();","ftrace(&[3,active as u32,flag(result)],&[checkpoint.is_some() as u32]);")
        s=wrap(s,"applies","","ftrace(&[4,omitted_code(self),rule_code(rule)],&[result as u32,matches!(self.omitted,Some(BlockRule::Place(_))) as u32]);")
        s=wrap(s,"child_percent_basis","","trace_basis(self,result);")
        s=wrap(s,"include_overflow","let a=overflow_args(self,r,offset);","let v=self.overflow;ftrace(&a,&[fw(v.x),fw(v.y),fw(v.width),fw(v.height),a[11]]);")
        s=wrap(s,"baseline","let input=baseline_args(self.baselines,first,last,y);","let b=self.baselines;ftrace(&input,&[b.first.is_some() as u32,fo(b.first),b.last.is_some() as u32,fo(b.last)]);")
        s=wrap(s,"inline_place","","ftrace(&[18,s.position as u32,s.hypothetical_inline as u32,self.applies(BlockRule::InlineStaticPosition) as u32],&[result as u32]);")
        s=wrap(s,"bump","let input=[21,self.index as u32,self.walk().len() as u32,self.walk().last().map_or(0,|x|x.1 as u32)];","ftrace(&input,&[self.index as u32,self.walk().last().map_or(0,|x|x.1 as u32)]);")
        s=wrap(s,"advance","let input=advance_args(self);","trace_advance(&input,self);")
        s=wrap(s,"drop","let raw=drop_args(self);","""ftrace(&raw,&[if raw[1]==0{0}else{raw[3]},raw[1]*raw[4],raw[1]*raw[5],raw[1]*raw[6]]);""")
        s=one(s,"let owner_vertical = ctx.tree.style(ctx.node).writing.mode.is_vertical();","""let writing_mode=ctx.tree.style(ctx.node).writing.mode;let owner_vertical=writing_mode.is_vertical();""")
        s=one(s,"if !has_scroll && has_scrollable_area(r) {","""let row=position_args(self,r,style,writing_mode,has_oof);ftrace(&row,&[if has_scroll{if positioned(style){2}else{1}}else if has_scrollable_area(r){3}else{0},has_oof as u32]);
        if !has_scroll && has_scrollable_area(r) {""")
        s=one(s,"let mut end = self.cursor;","""let mut input=end_args(self,Z);
        let mut end = self.cursor;""")
        s=one(s,"let has_pending = self.pending","input[13]=fw(padding_end);let has_pending = self.pending")
        s=one(s,"if self\n            .extras\n            .as_deref_mut()\n            .is_some_and(|ex| ex.alignment.begin(free))","""trace_end(&input,end,self,free);
        if self.extras.as_deref_mut().is_some_and(|ex| ex.alignment.begin(free))""")
        s=one(s,"self.separate = ctx.tree.parent(ctx.node).is_none()","let root=ctx.tree.parent(ctx.node).is_none();self.separate = root")
        s=one(s,"let can_independent = matches!(self.kind","""let init_row=init_args(self,root,children_len,s,column_content);ftrace(&init_row,&[self.separate as u32,(!self.rects().is_empty()||(!self.separate&&(!leaf||self.own_text)&&self.space.exclusions.is_some())) as u32,
            fw(self.resolved_leading),self.adjoins as u32,fw(self.pending.positive),fw(self.pending.negative),
            self.cursor.raw() as u32,(self.cursor.raw()>>32) as u32,self.scroll_content().is_some() as u32,
            self.extras.as_deref().is_some_and(|e|e.alignment.is_active()) as u32,
            (matches!(self.kind,QuestionTag::Layout)&&!self.own_text&&!column_content&&children_len>0&&self.omitted.is_none()) as u32]);
        let can_independent = matches!(self.kind""")
        s=one(s,"if !self.intrinsic() && leaf", "let leaf_row=leaf_args(self,s,leaf);if !self.intrinsic() && leaf")
        s=one(s,"self.phase = Phase::MaxMeasure;","ftrace(&leaf_row,&[3]);self.phase = Phase::MaxMeasure;")
        s=one(s,"self.phase = Phase::NaturalWidth;","""ftrace(&leaf_row,&[4,(self.space.ignore_own_size[0]||has_kw) as u32,(self.space.ignore_own_bounds[0]||has_kw) as u32]);self.phase = Phase::NaturalWidth;""")
        s=one(s,"if leaf && !self.own_text {\n            self.complete_flow(ctx);","""if leaf && !self.own_text {
            ftrace(&leaf_row,&[if leaf_row[3]!=2&&leaf_row[4]==0{2}else{1}]);self.complete_flow(ctx);""")
        s=one(s,"        FrameStep::Continue\n    }\n    #[inline(never)]\n    fn complete_flow","""        if !leaf || self.own_text{ftrace(&leaf_row,&[])}
        FrameStep::Continue
    }
    #[inline(never)]
    fn complete_flow""")
        s=one(s,"self.extras().pending_oof.push_back(OutOfFlow {","""let r=oof_args(self,writing,aligned.is_some());
                ftrace(&r,&[fw(at.x),fw(at.y),(aligned.is_some()&&writing.mode.is_vertical()) as u32,(self.justify.is_some()&&self.metrics.inner(0).is_some()) as u32]);
                self.extras().pending_oof.push_back(OutOfFlow {""")
        s=one(s,"let result = self.advance(ctx, budget, scan);","""let result = self.advance(ctx, budget, scan);
            let budget_row=[28,steps-1,before,budget.remaining,matches!(result,FrameStep::Continue) as u32];""")
        s=one(s,"if !matches!(result, FrameStep::Continue) {","""ftrace(&budget_row,&[steps,(budget_row[3]==before) as u32,budget.remaining,(matches!(result,FrameStep::Continue)&&steps<64&&budget.remaining>0) as u32]);
            if !matches!(result, FrameStep::Continue) {""")
        # Observe the actual callbacks and their branches. Do not fetch
        # a second copy of a child span or its parent's key for the trace.
        s=one(s,"let result = self.advance(ctx, budget, scan);","""let w=&budget.layout_work;
            let mut counters=[29,w.scroll_rectangles,scroll_before,0,self.unused_overflow_folds,w.aligned_block_records,aligned_before,0,
                w.exclusion_visits,0,self.exclusion_reported,w.positioned_place_reads,0];
            let result = self.advance(ctx, budget, scan);
            counters[3]=self.scroll_content().map_or(0,|s|s.visits());
            counters[4]=self.unused_overflow_folds;counters[7]=self.aligned_records;counters[9]=self.exclusion_visits;counters[12]=self.place_reads;""")
        s=one(s,"if before == budget.remaining {","""let w=&budget.layout_work;
            if counters[2]!=counters[3] || counters[4]!=0 || counters[6]!=counters[7] || counters[9]!=counters[10] || counters[12]!=0{
                ftrace(&counters,&[w.scroll_rectangles,w.aligned_block_records,w.exclusion_visits,self.exclusion_reported,w.positioned_place_reads]);
            }
            if before == budget.remaining {""")
        s=one(s,"if logical::logical_size(writing, natural.size)[0] <= self.metrics.used(0, Z) {","""let size=logical::logical_size(writing,natural.size)[0];let used=self.metrics.used(0,Z);
                let probe=[26,4,fw(size),fw(used)];
                if size<=used{ftrace(&probe,&[1]);""")
        s=one(s,"                self.phase = Phase::Children;\n            }\n            Phase::Children =>","""                ftrace(&probe,&[3]);self.phase = Phase::Children;
            }
            Phase::Children =>""")
        s=one(s,"InlineStep::Done => self.phase = Phase::Children,","InlineStep::Done => {ftrace(&[26,6],&[3]);self.phase = Phase::Children},")
        s=one(s,"InlineStep::Work(step) => {","InlineStep::Work(step) => {ftrace(&[26,6,0,0,1],&[2]);")
        s=one(s,"if alignment.step(self) {\n                    self.after_flow(ctx);\n                }","""if alignment.step(self) {
                    ftrace(&[26,9,0,0,0,1],&[4]);self.after_flow(ctx);
                }else{ftrace(&[26,9],&[5])}""")
        s=wrap(s,"after_flow","", """let n=self.extras.as_deref().map_or(0,|e|e.pending_oof.len());
            let w=ctx.tree.style(ctx.node).writing.mode;ftrace(&[16,w as u32,n as u32],&[w.is_vertical() as u32,phase_code(self)]);""")
        s=one(s,"if can_independent {\n                self.independent = true;","""if can_independent {
                ftrace(&[33,1,1,1],&[1,1]);self.independent = true;""")
        s=one(s,"self.independent = can_independent;","""self.independent = can_independent;
        ftrace(&[33,1,can_independent as u32,init_row[16]],&[self.independent as u32,3,init_row[16]]);""")
        s=wrap(s,"prepare_for_pool","let held=self.held.is_some();","ftrace(&[27,0,held as u32],&[result as u32]);","impl SolverFrame for MeasuredBlockFrame")
        s=wrap(s,"recycle","let mut before=pool_row(self);before[0]=27;","let mut out=pool_row(self);out[1]=result as u32;ftrace(&before,&out[1..]);","impl SolverFrame for MeasuredBlockFrame")
        s=wrap(s,"allows_cold_inline_dispatch","","ftrace(&[27,2,omitted_code(self)],&[result as u32]);","impl SolverFrame for MeasuredBlockFrame")
        s=one(s,"if self.independent {\n            run.keep();\n        }","""if self.independent {
            run.keep();ftrace(&[27,3,1],&[1]);
        }else{ftrace(&[27,3],&[])}""")
        s=one(s,"let metrics = if column_content {","let admit=admission(&self.space,s);let metrics = if column_content {")
        s=one(s,"let Available::Definite(width) = self.space.available[0] else {","let Available::Definite(width) = self.space.available[0] else {ftrace(&admit,&[3]);")
        s=one(s,"Ok(Metrics::column_content(width))","ftrace(&admit,&[4]);Ok(Metrics::column_content(width))")
        s=one(s,"Metrics::new(s, &self.space, ctx.tree.calc_table())","ftrace(&admit,&[2]);Metrics::new(s, &self.space, ctx.tree.calc_table())")
        s=one(s,"// CSS Display 3 §2.6:", "ftrace(&admission(&self.space,s),&[1]); // CSS Display 3 §2.6:")
        s+=read("record")
        if extra:s+=read("extra")
    else:
        s=s[:s.index("fn alignment_baseline")]+read("adapter/base")+s[s.index("mod clamp;"):]
        s=s[:s.index("pub fn block_factory(")]+read("adapter/factories")+s[s.index("/// The inline formatting phase"):]
        s=s[:s.index("impl BlockFrame {")]+read("adapter/frame")+read("adapter/start")+read("adapter/walk")+read("adapter/step")+s[s.index("\nmod geo;"):]
        s=one(s,"justify: Option<&'static flow::Alignment>,","justify: u32,")
    pack=read("adapter/pack")
    if not record:
        pack=one(pack,"f.justify.is_some() as u32","f.justify")
        assert "flow::Alignment" not in s and "flow::ALIGNMENT" not in s
    p.write_text(s+"\n"+pack)
