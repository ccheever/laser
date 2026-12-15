use crate::incremental::{finished, parent_summary_eq, ObservedAnswer, obs_wire};
use crate::*;
fn message(op:u32,solver:&str,answer:&str,actual:&str)->String {
    let mut bytes=vec![0;solver.len()+answer.len()+actual.len()+32];
    let needed=observe_k::la_obs_comparison_message(op,solver.as_bytes(),answer.as_bytes(),actual.as_bytes(),&mut bytes).unwrap();
    let size=u32::try_from(needed).expect("comparison message length") as usize;
    assert!(size>0 && size<=bytes.len());
    bytes.truncate(size);
    String::from_utf8(bytes).unwrap()
}
impl LayoutJob {
    pub fn accepted_child_layout(&self,node:NodeKey)->Option<(FragmentId,u64,bool)> {
        let r=obs_wire::row(self.state.caches.observation(&node));
        let mark=self.state.bookmarks.get(&node);
        let mut answer=[0;3];
        observe_k::la_layout_job_accepted_child_layout(&r,mark.map_or(0,|m|(1<<32)|m.fragment.0 as u64),
            mark.map_or(0,|m|m.serial),&mut answer).unwrap().then(||(FragmentId(answer[0] as u32),answer[1],answer[2]!=0))
    }
    pub fn compare_observations(&self,node:NodeKey,fresh:&mut Self,other:NodeKey)->Result<usize,String> {
        finished!(fresh,"compare_observations","turn");
        let obs=self.state.caches.observation(&node);
        let r=obs_wire::row(obs);
        let lineage=obs.is_some_and(|o|self.asked_by_accepted_layout(node,o,false));
        let epoch=if fresh.tree().contains(other){fresh.tree().epoch(other).0}else{0};
        let mut c=[0;7];
        let step=|c:&mut [u64],reply,value,eq|observe_k::la_layout_job_compare_observations(&r,lineage,epoch,c,reply,value,eq).unwrap();
        let mut op=step(&mut c,0,0,false);
        while op==1 {
            let (solver,answer)=&obs.unwrap().questions[c[0] as usize];
            let q=match c[3] {
                0=>QuestionKind::Layout(self.arena().space(SpaceId(c[4] as u32))),
                1=>QuestionKind::Measure(self.arena().space(SpaceId(c[4] as u32))),
                _=>{let ObservedAnswer::Intrinsic(a)=answer else{unreachable!()};
                    QuestionKind::Intrinsic(IntrinsicInput{epoch:Epoch(c[4]),..a.input})}
            };
            let actual={
                let slices=LayoutCheckpoints::default();
                let mut counts=RevalidationResult::default();
                let mut task=core::pin::pin!(fresh.run_isolated(other,obs_wire::from_solver(c[2]),q,&slices,&mut counts));
                loop {
                    match slices.poll(task.as_mut(),&mut Budget::new(u32::try_from(c[1]).unwrap())) {
                        core::task::Poll::Pending=>assert_eq!(step(&mut c,4,0,false),4),
                        core::task::Poll::Ready(Ok(a))=>break a,
                        core::task::Poll::Ready(Err(e))=>{
                            let status=step(&mut c,3,0,false);
                            return Err(message(status,"","",&format!("{e:?}")));
                        }
                    }
                }
            };
            op=match actual {
                FrameAnswer::Layout(id)=>{
                    let eq=c[3]!=2 && parent_summary_eq(self.tree().style(node),&self.arena().get(FragmentId(c[5] as u32)),&fresh.arena().get(id));
                    step(&mut c,1,id.0 as u64,eq)
                }
                FrameAnswer::Intrinsic(s)=>step(&mut c,2,obs_wire::sizes(s),false),
            };
            if c[6]!=0 {fresh.arena().release(FragmentId(c[6] as u32));}
            if op==2 {return Err(message(op,&format!("{solver:?}"),&obs_wire::answer_text(answer),&format!("{actual:?}")));}
        }
        assert_eq!(op,0);
        Ok(c[0] as usize)
    }
}
