from pathlib import Path
from workspace import method
from scheduler import span

def install(src):
    path=src/"shaper.rs"
    shaper=path.read_text()
    start=shaper.index("impl Shaper for DeterministicShaper")
    shaper=method(shaper,"metrics",start=start,body="""
        let mut row=[0;7];
        jobs_k::ffi::la_jobs_font_metrics(self.em.to_bits(),font.0,font.size().to_bits(),&mut row).unwrap();
        let [ascent,descent,line_gap,x_height,alphabetic_baseline,ideographic_baseline,hanging_baseline]=
            row.map(|v| f32::from_bits(v as u32));
        FontMetrics {ascent,descent,line_gap,x_height,alphabetic_baseline,ideographic_baseline,hanging_baseline}
    """)
    shaper=shaper[:start]+shaper[start:].replace("fn metrics(&mut self, _: FontId)", "fn metrics(&mut self, font: FontId)",1)
    shaper=method(shaper,"fallback",start=start,body="""
        let mut row=[0;5];
        jobs_k::ffi::la_jobs_font_fallback(text.len() as u64,style.font.0,style.font.size().to_bits(),
            style.size.to_bits(),style.weight.into(),style.features.0,lang.0,&mut row).unwrap();
        match row[0] {
            0=>Vec::new(),
            1=>vec![(row[1] as usize..row[2] as usize,FontInstance(row[3] as u32,row[4] as u32))],
            _=>unreachable!(),
        }
    """)
    shaper=shaper[:start]+shaper[start:].replace("style: &FontStyle, _: Lang", "style: &FontStyle, lang: Lang",1)
    shaper=method(shaper,"capabilities",start=start,body="""
        let flags=jobs_k::ffi::la_jobs_font_capabilities().unwrap();
        ShaperCapabilities {range_in_context:flags&1!=0,unsafe_to_break:flags&2!=0,unsafe_to_concat:flags&4!=0}
    """)
    path.write_text(method(shaper,"shape",start=start,
                           body=Path(__file__).with_name("deterministic.rs").read_text()))
    path=src/"job/shaping.rs"
    s=path.read_text()
    s=span(s,"const GLYPHS_PER_CHECK","pub(crate) trait ShapeStore","")
    s=span(s,"/// The runs a job's cache","impl ShapeStore for ShapeTables",'''
pub(crate) struct ShapeTables {
    pub(crate) pending:Vec<Option<(usize,ShapeInput)>>,
    pub(crate) directory:[u64;3],
    buckets:Vec<u64>,
    rows:Vec<[u64;8]>,
    batch:[u64;2],
    pub(crate) checking:JobQueue<CheckingShape>,
    pub(crate) shapes:Vec<(Rc<ShapeInput>,Rc<ShapedRun>)>,
    keys:Vec<u64>,
}
impl Default for ShapeTables {
    fn default()->Self {
        Self{pending:Vec::new(),batch:[0;2],directory:[0;3],buckets:Vec::new(),rows:Vec::new(),checking:JobQueue::new(),shapes:Vec::new(),
            keys:vec![0;k::la_jobs_limit(3).unwrap() as usize]}
    }
}
''')
    s=method(s,"close",start=s.index("impl ShapeStore for ShapeTables"),body="""
        let Self{pending,directory,checking,shapes,keys,batch:_,buckets:_,rows:_}=*self;
        let mut slots=vec![0;shapes.len()];
        let n=k::la_jobs_owners(&keys,&mut slots).unwrap() as usize;
        let mut texts=Some(slots[..n].iter().map(|&i|shapes[i as usize].0.paragraph.clone()).collect::<Vec<_>>());
        let mut order=Some(shapes.iter().map(|v|v.0.clone()).collect::<Vec<_>>());
        let mut runs=Some(shapes);
        let mut issued=Some(pending);
        let mut fifo=Some(checking);
        let mut action=0;
        loop {
            action=k::la_jobs_shape_release(false,directory[2]!=0,action).unwrap();
            match action {
                0=>break,
                4=>arena.retire_steps(issued.take().unwrap().into_iter().flatten().map(drop)),
                5=>arena.retire_values(fifo.take().unwrap()),
                6=>arena.retire_values(runs.take().unwrap()),
                7=>arena.retire_values(order.take().unwrap()),
                8=>arena.retire_values(texts.take().unwrap()),
                _=>unreachable!()
            }
        }
    """)
    s=method(s,"close",start=s.index("impl ShapePost for Posting"),body="""
        let mut requests=Some(self.batch.requests);
        let mut inputs=Some(self.inputs);
        let mut tickets=Some(self.tickets);
        let mut action=0;
        loop {
            action=k::la_jobs_shape_release(true,false,action).unwrap();
            match action {
                0=>break,
                1=>arena.retire_values(requests.take().unwrap()),
                2=>arena.retire_values(inputs.take().unwrap()),
                3=>arena.retire_values(tickets.take().unwrap()),
                _=>unreachable!()
            }
        }
    """)
    s=span(s,"        self.state.arena.with_lines(id, read)","    }", """
        let mut visit=Some(read);
        let mut reply=None;
        let mut records:Option<Rc<Vec<LineRecord>>>=None;
        let mut op=0;
        let mut out=[0];
        loop {
            op=k::la_jobs_lines(op,id.0,records.as_ref().map_or(0,|v|crate::job::job_count(v.len())),records.is_some(),&mut out).unwrap();
            match op {
                0=>return reply.unwrap(),
                1=>records=Some(self.state.arena.lines(LinesId(u32::try_from(out[0]).unwrap()))),
                2=>reply=Some(visit.take().unwrap()(&records.as_ref().unwrap()[..out[0] as usize])),
                3=>records=None,
                _=>panic!("unknown lines")
            }
        }
""")
    s=method(s,"set_shaper",body="""
        self.state.shaper=if k::la_jobs_set_shaper(shaper.is_some()).unwrap(){shaper}else{None};
    """)
    s=span(s,"        let Some(shaper) = self.state.shaper.as_mut()", "        let frame = w.stack", """        if k::la_jobs_service(self.state.shaper.is_some(),true).unwrap()==0 {return false}
        let shaper=self.state.shaper.as_mut().unwrap();
""")
    s=method(s,"finish",start=s.index("impl ShapePost for Posting"),body="""
        assert!(k::la_jobs_ticket_batch(&mut tables.batch,job_id,crate::job::job_count(self.tickets.len()),true).unwrap(),
            "assertion failed: tables.pending.insert(job_id, self.tickets).is_none()");
        assert_eq!(self.tickets.len(),self.batch.requests.len());
        for (index,(t,input)) in self.tickets.into_iter().zip(&self.batch.requests) {
            assert_eq!(t.job_id,job_id);
            tables.issue(*t,index,input.clone());
        }
        self.batch
    """)
    s=s.replace("!req.is_valid()", "k::la_jobs_service(true,valid_request(&input)).unwrap()==1")
    s=s.replace("req.accepts(&run)", "check_all(&input,&run)")
    s=s.replace("if valid && end < check.run.glyphs.len()", "if k::la_jobs_shape_stage(crate::job::job_count(end),crate::job::job_count(check.run.glyphs.len()),valid).unwrap()==1")
    pos=s.index("    pub(super) fn start_post(")
    s=s[:pos]+s[pos:].replace("let frame = w.stack.last_mut().unwrap();", """let count=crate::job::job_count(inputs.len());
        let frame = w.stack.last_mut().unwrap();""",1)
    s=span(s,"w.requested = inputs.len();","        frame.shaping.reserve", """let mut counts=[0;2];
        k::la_jobs_start_post(count,&mut counts).unwrap();
        [w.requested,w.received]=counts.map(|n|n as usize);
""")
    s=span(s,"    pub(super) fn post(","    /// Public for tests","")
    s+="\n"+Path(__file__).with_name("post.rs").read_text()
    s=span(s,"let tickets = tables.pending.get_mut","        let live = self.shape_is_current",'''let slot=tables.ticket_slot(ticket,false).ok_or(Stale)?;
        let (index,input)=tables.pending[slot as usize].take().unwrap();
        assert!(k::la_jobs_ticket_batch(&mut tables.batch,ticket.job_id,0,false).unwrap());
''')
    s=span(s,"        if live {","                self.state\n                    .shaping", """        let mut received=[self.state.current.as_ref().map_or(0,|w|crate::job::job_count(w.received))];
        let route=k::la_jobs_reply(live,result.is_ok(),result.as_ref().map_or(0,|r|crate::job::job_count(r.glyphs.len())),&mut received).unwrap();
        assert_ne!(route,3,"shape reply count exhausted");
        if let Some(w)=self.state.current.as_mut(){w.received=received[0] as usize;}
        match result {
            Ok(run) if route==2 => {
""")
    s=span(s,"let result = reply.and_then", "                self.finish_shape(ticket", """let valid=reply.as_ref().is_ok_and(|run|check_chunk(&input,run,0,run.glyphs.len()));
                let result=settle(ticket,index,&input,reply,valid);
""")
    s=span(s,"        self.finish_shape(\n            check.ticket,", "    }\n\n    fn finish_shape", """        let result=settle(check.ticket,check.index,&check.input,Ok(check.run),valid);
        self.finish_shape(check.ticket,check.index,check.input,result);
""")
    s=method(s,"shape_is_current",body="""
        if !k::la_jobs_current(&ticket_words(ticket),self.state.current.is_some(),self.state.txn.validating,self.state.serial,true,ticket.epoch.0).unwrap(){return false}
        let present=self.tree.contains(ticket.node);
        let epoch=if present{self.tree.epoch(ticket.node).0}else{0};
        k::la_jobs_current(&ticket_words(ticket),self.state.current.is_some(),self.state.txn.validating,self.state.serial,present,epoch).unwrap()
    """)
    s=span(s,"let request = check.input.request();","        check.checked = end;",'''let end=k::la_jobs_glyph_end(crate::job::job_count(check.checked),crate::job::job_count(check.run.glyphs.len())).unwrap() as usize;
        let valid=check_chunk(&check.input,&check.run,check.checked,end);
''')
    s=span(s,"            let stands = match tables.texts", "            run\n", """            let c=tables.standing(input.paragraph.hash());
            match k::la_jobs_cache(c.is_some(),c.is_some_and(|v|v.ptr_eq(&input.paragraph)),cache_window(input.paragraph.as_bytes()),cache_window(c.map_or(&[],|v|v.as_bytes()))).unwrap(){
                0=>{},
                1=>tables.publish(input,run.clone()),
                2=>{input.paragraph=c.unwrap().clone();tables.publish(input,run.clone());},
                _=>unreachable!()
            }
""")
    s=s.replace("if self.shape_is_current(ticket) {","let code=k::la_jobs_finish(self.shape_is_current(ticket),result.is_ok()).unwrap(); if code!=0 {").replace("if result.is_err() {\n                frame.provisional", "if k::la_jobs_finish(true,result.is_ok()).unwrap()==2 {\n                frame.provisional")
    s=s.replace("if all != 0 {","if k::la_jobs_await(crate::job::job_count(all)).unwrap() {")
    path.write_text(s+"\n"+Path(__file__).with_name("shape.rs").read_text())
    path=src/"incremental/state.rs"
    s=path.read_text()
    s=span(s,"tables.map_or(0, |t| t\n                .pending","            tables.map_or(0, |t| t.shapes","tables.map_or(0, |t| t.directory[2] as usize),\n")
    path.write_text(s.replace("t.shape_order.len()","t.shapes.len()").replace("|t| &t.checking","|t| t.checking.iter()"))
