use crate::tools_k::ffi;

impl Sim {
    pub fn permuted(&mut self, seed:u64)->Sim {
        let start=ffi::gc_sim_permuted(seed,false).unwrap();
        assert_eq!(start.command,12);
        let twin=self.checkpoint().open();
        let opened=ffi::gc_sim_permuted(start.remaining,true).unwrap();
        assert_eq!(opened.command,13);
        twin.world.store.work().permute(Some(opened.remaining));
        twin
    }
}

fn section(s:&Section)->u32 {
    use Section::*;
    match s {
        Identity=>1,Schema=>2,Clock=>3,Arguments=>4,ContentArguments=>5,Allocator=>6,
        Component(_)=>7,Resource(_)=>8,Input=>9,Messages=>10,Cues=>11,Emitted=>12,Capability(_)=>13,
    }
}

pub fn first_order_dependence(a:&Sim,b:&Sim,script:&Script)->Option<OrderDependence> {
    let events=script.events.len().try_into().unwrap();
    let mut op=ffi::gc_first_order_dependence(0,0,events,a.tick().0,b.tick().0,script.ticks,true,false,0).unwrap();
    let (mut x,mut y)=(None,None);
    let mut found=None;
    loop {
        let mut skip=false;
        let mut tag=0;
        match op.command {
            1=>x=Some(a.order_copy()),
            2=>y=Some(b.order_copy()),
            3|4=>{
                let sim=if op.command==3 {&mut x} else {&mut y};
                sim.as_mut().unwrap().input(script.events[op.event as usize].clone())
                    .unwrap_or_else(|e|panic!("order test script: {e}"));
            }
            5=>x.as_mut().unwrap().step(1),
            6=>y.as_mut().unwrap().step(1),
            7=>{
                let left=x.as_ref().unwrap();
                found=first_difference(&left.save(),&y.as_ref().unwrap().save()).expect("the simulations' own saves are read");
                if let Some(d)=&found {
                    tag=section(&d.section);
                    skip=left.world.store.work().fault(Fault::OrderSkipsEmitted);
                }
            }
            8=>return Some(OrderDependence{tick:Tick(op.tick),difference:found.unwrap()}),
            9=>return None,
            10=>panic!("order test needs simulations at the same tick"),
            _=>panic!("invalid order trial"),
        }
        op=ffi::gc_first_order_dependence(op.command,op.event,events,op.tick,0,op.remaining,true,skip,tag).unwrap();
    }
}
