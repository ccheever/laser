use exact_core::{CoreFault,CoreVerdict,RefusalCause,SlotId};

struct Core {stop:usize, calls:Vec<u64>, selected:u64, turns:usize}
struct Session {core:Core}
include!("original_layout_step.rs");

fn word(id:SlotId)->u64{u64::from(id.slot) | (u64::from(id.generation)<<32)}
impl Core {
    fn turn(&mut self, f:impl FnOnce(&mut Self)->Result<(),CoreFault>)->Result<(),CoreVerdict> {
        self.turns+=1;
        f(self).map_err(|e|CoreVerdict::Refused(RefusalCause::Fault(e)))
    }
    fn set_covered(&mut self,id:SlotId,covered:bool)->Result<(),CoreFault>{
        self.selected|=u64::from(covered)<<self.calls.len();
        self.calls.push(word(id));
        if self.calls.len()>self.stop {Err(CoreFault::InvalidPlan)} else {Ok(())}
    }
    fn set_intrinsic_size(&mut self,id:SlotId,size:Option<(f32,f32)>)->Result<(),CoreFault>{
        self.set_covered(id,size.is_some())
    }
}
pub fn cases(){
    let ids=[SlotId::initial(1),SlotId{slot:1,generation:u32::MAX},SlotId::initial(1),
             SlotId{slot:u32::MAX,generation:0},SlotId::initial(0),SlotId::initial(7)];
    for headers in [false,true] {
        for first in 0..=ids.len() {
            for second in 0..=if headers {ids.len()-first}else{0} {
                let n=first+second;
                let keys:Vec<_>=ids[..n].iter().copied().map(word).collect();
                for stop in 0..=n+1 {
                    for mask in if headers {vec![0]}else{vec![0,21,42,63]} {
                        let mut s=Session{core:Core{stop,calls:vec![],selected:0,turns:0}};
                        let mut polls=0;
                        let result=if headers {
                            s.set_covered_headers(&ids[..first],&ids[first..n])
                        }else{
                            let mut iter=ids[..n].iter().copied().enumerate();
                            s.set_intrinsic_sizes(std::iter::from_fn(||{
                                polls+=1;
                                iter.next().map(|(i,id)|(id,(mask&(1<<i)!=0).then_some((1.,2.))))
                            }))
                        };
                        assert_eq!(s.core.turns,1);
                        let mut output=vec![result.is_err().into(),s.core.calls.len() as u64,polls,s.core.selected];
                        output.extend_from_slice(&s.core.calls);
                        let input=[headers.into(),first as u64,second as u64,stop as u64,mask];
                        super::record(&format!("layout_step_{}_{first}",u8::from(headers)),215,"",&keys,&input,0,&output);
                    }
                }
            }
        }
    }
}
