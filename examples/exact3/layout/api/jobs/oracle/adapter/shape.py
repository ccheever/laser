from pathlib import Path
from workspace import method
from scheduler import span

def install(src):
    path=src/"job/shaping.rs"
    s=path.read_text()
    s=span(s,"const GLYPHS_PER_CHECK","pub(crate) trait ShapeStore","")
    s=span(s,"/// The runs a job's cache","impl ShapeStore for ShapeTables",'''
pub(crate) struct ShapeTables {
    pub(crate) pending:Vec<Option<(usize,ShapeInput)>>,
    pub(crate) directory:Vec<u64>,
    pub(crate) checking:VecDeque<CheckingShape>,
    pub(crate) shapes:Vec<(Rc<ShapeInput>,Rc<ShapedRun>)>,
    keys:Vec<u64>,
}
impl Default for ShapeTables {
    fn default()->Self {
        Self{pending:Vec::new(),directory:vec![0;3],checking:VecDeque::new(),shapes:Vec::new(),
            keys:vec![0;k::la_jobs_limit(3).unwrap() as usize]}
    }
}
''')
    s=method(s,"close",start=s.index("impl ShapeStore for ShapeTables"),body="""
        let Self{pending,directory,checking,shapes,..}=*self;
        if directory[2]!=0 {arena.retire_steps(pending.into_iter().flatten().map(drop));}
        arena.retire_values(checking);
        arena.retire_values(shapes);
    """)
    s=method(s,"finish",start=s.index("impl ShapePost for Posting"),body="""
        for (t,(index,input)) in self.tickets {assert_eq!(t.job_id,job_id);tables.issue(t,index,input);}
        self.batch
    """)
    s=s.replace("!input.request().is_valid()", "!k::la_jobs_request_valid(&key(&input), input.paragraph.as_bytes()).unwrap()")
    s=s.replace("!req.is_valid()", "!k::la_jobs_request_valid(&key(&input), input.paragraph.as_bytes()).unwrap()")
    s=s.replace("req.accepts(&run)", "check_all(&input,&run)")
    s=s.replace("if valid && end < check.run.glyphs.len()", "if k::la_jobs_shape_stage(end.try_into().unwrap(),check.run.glyphs.len().try_into().unwrap(),valid).unwrap()==1")
    s=s.replace("0..32 {","0..k::la_jobs_limit(2).unwrap() {")
    s=s.replace("tables.texts.get(&input.paragraph.hash()).map(|t| &t.0)","tables.standing(input.paragraph.hash())")
    s=span(s,"let end = (compared + TEXT_A_POLL)","                // A reply between",'''let comparison=k::la_jobs_compare(text,held,compared.try_into().unwrap()).unwrap();
                if comparison>1 {
                    posting.held=Some((node,input,cached,comparison as usize));
                    return None;
                }
                let equal=comparison==1;
''')
    s=span(s,"match tables.standing(input.paragraph.hash())","            // A text that differs", """
                let stands=tables.standing(input.paragraph.hash());
                match k::la_jobs_compare_result(equal,stands.is_some_and(|v|v.ptr_eq(&input.paragraph)),
                    stands.is_some_and(|v|!v.ptr_eq(&cached))).unwrap() {
                    1=>{},
                    2=>{posting.held=Some((node,input,stands.unwrap().clone(),0)); return None;},
                    3=>{let own=core::mem::replace(&mut input.paragraph,cached.clone());posting.shared_text=Some((own,cached));},
                    4=>{posting.distinct=Some(input.paragraph.clone());differs=true;},
                    _=>unreachable!()
                }
            }
""")
    s=s.replace("tables.shapes.get_key_value(&input)","tables.lookup(&input)")
    s=span(s,"let tickets = tables.pending.get_mut","        let live = self.shape_is_current",'''let slot=k::la_jobs_pending(&mut tables.directory,&ticket_words(ticket),0,false).unwrap().checked_sub(1).ok_or(Stale)?;
        let (index,input)=tables.pending[slot as usize].take().unwrap();
''')
    s=s.replace("run.glyphs.len() > GLYPHS_PER_CHECK","run.glyphs.len() > k::la_jobs_limit(0).unwrap() as usize")
    s=span(s,"input\n                        .request()\n                        .accepts(&run)","                        .then_some(run)","check_chunk(&input,&run,0,run.glyphs.len())\n")
    s=method(s,"shape_is_current",body="""
        let present=self.tree.contains(ticket.node);
        let epoch=if present{self.tree.epoch(ticket.node).0}else{0};
        k::la_jobs_current(&ticket_words(ticket),self.state.current.is_some(),self.state.txn.validating,self.state.serial,present,epoch).unwrap()
    """)
    s=span(s,"let request = check.input.request();","        check.checked = end;",'''let end=k::la_jobs_glyph_end(check.checked.try_into().unwrap(),check.run.glyphs.len().try_into().unwrap()).unwrap() as usize;
        let valid=check_chunk(&check.input,&check.run,check.checked,end);
''')
    s=s.replace("tables.texts.get(&input.paragraph.hash())","tables.standing(input.paragraph.hash())")
    s=s.replace("Some((text, _)) if","Some(text) if")
    s=s.replace("input.paragraph.len() <= TEXT_A_POLL\n                        && input.paragraph.as_str() == text.as_str()","k::la_jobs_compare(input.paragraph.as_bytes(),text.as_bytes(),0).unwrap()==1")
    s=span(s,"if stands && !tables.shapes.contains_key","            run\n",'''if stands {tables.publish(input,run.clone());}
''')
    path.write_text(s+"\n"+Path(__file__).with_name("shape.rs").read_text())
    path=src/"incremental/state.rs"
    s=path.read_text()
    s=span(s,"tables.map_or(0, |t| t\n                .pending","            tables.map_or(0, |t| t.shapes","tables.map_or(0, |t| t.directory[2] as usize),\n")
    path.write_text(s.replace("t.shape_order.len()","t.shapes.len()"))
