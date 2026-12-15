from pathlib import Path
here=Path(__file__).resolve().parent
def read(name):return (here/(name+".rs")).read_text()
def wrap(s,name,before,after):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n    }",i)
    return s[:i]+before+"let result=(||{"+s[i:j]+"})();"+after+"result"+s[j:]
def install(work,record,extra=False):
    src=work/"layout/block/src"
    p=src/"inline_cache.rs"
    s=p.read_text()
    keys=read("adapter/key")
    if record:
        s=s.replace("    index: HashMap","    log: History,\n    index: HashMap",1).replace("            index: HashMap","            log: History::new(max_bytes),\n            index: HashMap",1)
        s=wrap(s,"get","let r=command(0,key,0);let slot=self.index.get(&key).map_or(0,|i|i+1);","self.trace(r,slot,usize::from(result.is_some()));")
        s=wrap(s,"insert","let r=command(1,key,core.estimated_bytes());let prior=self.index.get(&key).copied();let n=self.slots.len();",
           """let (slot,action)=if r_cost(&r).max(64)>self.max_bytes{(0,0)}else if let Some(i)=prior{(i+1,2)}else{(n+1,3)};
           assert_eq!(result.len(),self.log.removed.len()+usize::from(action==2));self.trace(r,slot,action);""")
        s=s.replace("let slot = self.head?;","let slot = self.head?;self.log.removed.push(slot+1);")
        i=s.index("{",s.index("fn mix_text_node("))+1
        j=s.index("\n}",i)
        s=s[:i]+"let r=mix_input(digest,node,epoch,version);let result=(||{"+s[i:j]+"})();let mut dst=[0;16];dst[..2].copy_from_slice(&wide(result));lb_native::record_packet(&r,&dst);result"+s[j:]
        s+=keys+read("cache_record")
    else:
        s=s.replace("::{DefaultHasher, HashMap}","::DefaultHasher")
        s=s[:s.index("struct LruSlot")]+keys+read("adapter/cache")+s[s.index("#[cfg(test)]"):]
    if extra:s+=read("cache_extra")
    p.write_text(s)
    p=src/"shaper.rs"
    s=p.read_text()
    if record:
        s=wrap(s,"configure","let r=config(styles,at,env,epoch,self.revision);","let [a,b]=pair(self.revision);trace(&r,&[result as u32,a,b]);")
        s=wrap(s,"receive","let r=[3,self.answers.borrow().len() as u32,results.len() as u32];","trace(&r,&[self.answers.borrow().len() as u32,result as u32]);")
        s=wrap(s,"poll_batch","""let p=self.preparation.as_ref().unwrap();
            let r=[4,p.outgoing.borrow().len() as u32,self.pending.len() as u32,p.answers.borrow().len() as u32,p.posted.get() as u32];""",
            """trace(&r,&[self.preparation.as_ref().unwrap().posted.get() as u32,r[2]-self.pending.len() as u32,result.is_ready() as u32]);""")
        s=wrap(s,"take_post","let r=[5,self.posted.get() as u32];","trace(&r,&[result.is_some() as u32,self.posted.get() as u32]);")
        s=wrap(s,"poll_text","let r=text_input(self,shown);","trace(&r,&[self.compared as u32,match &result{Poll::Pending=>0,Poll::Ready(None)=>1,_=>2}]);")
        i=s.index("impl FailedRun")
        s=s[:i]+wrap(s[i:],"step","let r=failed_input(self);","failed_output(self,&r,&result);")
        s=wrap(s,"step","let r=copies(&self.from,copy_lens(self));","let l=copy_lens(self);trace(&r,&[if result.is_some(){r[1]}else{l[0] as u32},if result.is_some(){r[2]}else{l[1] as u32},if result.is_some(){r[3]}else{l[2] as u32},result.is_some() as u32]);")
        s=wrap(s,"queue","let r=[10,self.ready.contains_key(&input) as u32,self.preparation.is_some() as u32];let n=self.pending.len();let m=self.preparation.as_ref().map_or(0,|io|io.outgoing.borrow().len());","trace(&r,&[(self.pending.len()-n) as u32,(self.preparation.as_ref().map_or(0,|io|io.outgoing.borrow().len())-m) as u32]);")
        s=wrap(s,"metrics","let r=[11,font.0,font.size().to_bits(),self.em.get(&font).copied().unwrap_or(16.).to_bits()];let use_it=self.services.is_none()&&!self.metrics.contains_key(&font);","if use_it{trace(&r,&details(result));}")
        s=s.replace("let input = self.input(r);\n        if let Some(failed)", """let input=self.input(r);
          let route=decision(input.target.len(),self.ready.get(&input),self.failed.is_some(),self.copying.as_ref().is_some_and(|c|c.input==input),true);
          if let Some(failed)""")
        for old,tag in [("let poll = failed.step();",6),("let shaper = self.deterministic(input.font);",5),("self.copying = Some(Box::new(Copying",3),("let Some(run) = copying.step()",4)]:
            assert s.count(old)==1,old
            s=s.replace(old,"trace(&route,&["+str(tag)+"]);"+old)
        s=s.replace("let run = self.shape(r);","let run = self.shape(r);trace(&route,&[if self.pending.is_empty(){if matches!(self.ready.get(&input),Some(Some(Ok(_)))){1}else{2}}else{0}]);")
        s=s.replace("match self.ready.get(&input) {","let route=decision(input.target.len(),self.ready.get(&input),false,false,false);match self.ready.get(&input) {")
        s=s.replace("=> return (**run).clone(),","=> {trace(&route,&[1]);return (**run).clone()},").replace("Some(Some(Err(_))) => {}","Some(Some(Err(_))) => {trace(&route,&[2]);}").replace("self.queue(input);","trace(&route,&[0]);self.queue(input);")
        s+=read("adapter/pack")+read("shaper_record")
    else:
        s=s.replace("collections::{BTreeMap, VecDeque}","collections::VecDeque").replace("use exact_layout::no_std_collections::HashMap;","")
        s=s[:s.index("pub(crate) struct PreparationReply")]+read("adapter/pack")+read("adapter/batch")+s[s.index("#[cfg(test)]"):]
    if extra:s+=read("shaper_extra")
    p.write_text(s)
