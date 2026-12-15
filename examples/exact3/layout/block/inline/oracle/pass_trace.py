def install(s,sub,wrap):
    def edit(a,b):
        nonlocal s
        s=sub(s,a,b)
    s=wrap(s,"cache_key","let row=cache_row(self,f);","trace(row,&[answer.is_some() as u32,answer.as_ref().map_or(0,|key|(key.tab_size_bits>>32) as u32)]);")
    for old,reply in [
        ("if let Some((mut float, restart)) = self.placing.take() {","1"),
        ("if let Some(output) = &mut self.emit {","2"),
        ("if !self.initialized {","3"),
        ("if self.waiting {","5,self.preparing.is_some() as u32"),
        ("if let Some((mut cursor, mut kept)) = self.min_filter.take() {","6"),
        ("if let Some(&rect) = f.rects().get(self.indexed) {","8,(self.indexed+1) as u32")]:
        edit(old,"let stage=phase(self,f);"+old+"trace(stage,&["+reply+"]);")
    edit("if self.configured < self.styles.len() {\n            if self.configured == 0","if self.configured < self.styles.len() {trace(phase(self,f),&[4,(self.configured==0) as u32]);\n            if self.configured == 0")
    edit("let cache_key = self.cache_key(f, ctx);","trace(phase(self,f),&[7,self.preparing.is_some() as u32]);let cache_key=self.cache_key(f,ctx);")
    edit("let rects = f.rects();","trace(phase(self,f),&[9]);let rects=f.rects();")
    edit("if self.preparing.is_none() {","if self.preparing.is_none() {let mut settings_row=prepare_row(self,f);")
    edit('"text-indent",','"text-indent",')
    edit("return InlineStep::Work(FrameStep::Refuse(LayoutRefusal::UnlinkedSolver(", "trace(settings_row,&[1]);return InlineStep::Work(FrameStep::Refuse(LayoutRefusal::UnlinkedSolver(")
    edit(".filter(|core| {",""".filter(|core| {
                            settings_row[9]=(core.styles.as_slice()==self.styles.as_slice()) as u32;
                            settings_row[10]=(core.direction==settings.direction) as u32;
                            settings_row[11]=core.itemization.boxes.len() as u32;""")
    edit("if let Some(core) = cached {","trace(settings_row,&[0,w(settings.width),if !f.intrinsic(){0}else if self.min_pass{1}else{2},cached.is_some() as u32,0,settings_row[11]]);if let Some(core)=cached {")
    edit("let mut run = if self.committed <= 1 {","let first=float_row(self.leading_float_run,self.leading_float_peak,self.committed);let mut run=if self.committed<=1{")
    edit("let mut next = 0usize;","trace(first,&[w(run[0]),w(run[1]),w(peak),0,(self.committed<=1) as u32]);let mut next=0usize;")
    edit("let on_line = at >= line_start", "let item=float_node(run,peak,at,line_start,line_end,include_end,ctx.tree.style(node),dir,max_outer);let on_line=at>=line_start")
    edit("if !on_line {","if !on_line {trace(item,&[w(run[0]),w(run[1]),w(peak),(at<line_start) as u32]);")
    edit("next += 1;\n        }\n        if next > 0","trace(item,&[w(run[0]),w(run[1]),w(peak),1]);next+=1;}if next>0")
    edit("let policy = f","let mut row=bands_row(self,f,f.held.as_ref().and_then(|v|v.downcast_ref::<Held>()).and_then(|h|h.balance).is_some());let mut obs=[w(origin.x),w(origin.y),(f.shape_bands.is_some()&&p.settings.width>Z) as u32,0,0,0,0,0];let policy=f")
    edit("if let Some(policy) = policy {","if let Some(policy)=policy {obs[3]=1;")
    edit("let old = self.job.block;","let old=self.job.block;obs[3]=2;row[11]=budget.remaining;row[12]=w(old);")
    edit("budget.charge(probe.spent);","obs[4]=probe.remaining+probe.spent;row[13]=result.is_pending() as u32;row[14]=w(self.job.block);budget.charge(probe.spent);")
    edit("if let Some(next) = self.bands.next_bottom(origin.y + old) {","obs[5]=1;obs[6]=w(origin.y+old);if let Some(next)=self.bands.next_bottom(origin.y+old){row[15]=1;row[16]=w(next);")
    edit("self.job.block = next - origin.y;","self.job.block=next-origin.y;obs[7]=w(self.job.block);")
    edit("if !self.shaper.pending.is_empty() {","trace(row,&obs);let line_input=line_row(self,f,&result);if !self.shaper.pending.is_empty(){trace(line_input,&[1,self.replay as u32,self.committed as u32]);")
    edit("Ready::Pending => InlineStep::Work(FrameStep::Continue),","Ready::Pending=>{trace(line_input,&[0,self.replay as u32,self.committed as u32]);InlineStep::Work(FrameStep::Continue)},")
    edit("self.replay -= 1;","self.replay-=1;trace(line_input,&[2,self.replay as u32,self.committed as u32]);")
    edit("self.deferred.pop_front();","self.deferred.pop_front();trace(line_input,&[3,self.replay as u32,self.committed as u32]);")
    edit("self.committed += 1;","self.committed+=1;trace(line_input,&[if f.intrinsic(){4}else{5},self.replay as u32,self.committed as u32]);")
    edit("let (_, node) = self.deferred.pop_front().unwrap();","trace(line_input,&[6,self.replay as u32,self.committed as u32]);let (_,node)=self.deferred.pop_front().unwrap();")
    edit("Ready::Ready(None) => self.finish_pass(f, ctx),","Ready::Ready(None)=>{trace(line_input,&[7,self.replay as u32,self.committed as u32]);self.finish_pass(f,ctx)},")
    edit("let indent = if self.committed == 1 {","let mut width_row=packet(&[20,self.min_pass as u32,self.committed as u32,w(p.settings.indent),w(width),0,w(self.intrinsic_width)]);let indent=if self.committed==1{")
    edit("self.intrinsic_width.max(indent + width + float_width);","self.intrinsic_width.max(indent+width+float_width);width_row[5]=w(float_width);")
    edit("self.intrinsic_width.max(indent + width);\n                        }","self.intrinsic_width.max(indent+width);}trace(width_row,&[w(self.intrinsic_width)]);")
    edit("let inline_shift = if p.line_direction(&line)", "let mut output=output_row(self,f,&line,p.line_direction(&line));let mut edge=0;let mut band=0;let inline_shift=if p.line_direction(&line)")
    edit("bands(line.block, line.block + line.height)", "edge=w(line.block+line.height);band=1;bands(line.block,line.block+line.height)")
    edit(".map_or(p.settings.width, |&(_, right)| right)",".map_or(p.settings.width,|&(_,right)|{output[6]=1;output[7]=w(right);right})")
    edit("let direction = p.line_direction(&line);","trace(output,&[w(inline_shift),placeholders as u32,band,edge]);let direction=p.line_direction(&line);")
    s=wrap(s,"finish_pass","let mut fin=finish_row(self,f);let mut measured=0;","trace(fin,&[match answer{InlineStep::Done=>0,_ if self.min_filter.is_some()=>1,_=>2},w(f.intrinsics.min_content),w(f.intrinsics.max_content),measured]);")
    s=s.replace("self.intrinsic_width = self.intrinsic_width.max(float_width);","fin[8]=w(float_width);measured=1;self.intrinsic_width=self.intrinsic_width.max(float_width);")
    return s
