include!(env!("TINY_ABI"));
use std::sync::{Arc,Mutex};
include!("schedule.rs");
enum Note {Closed(()), Stopped(String), Live}
include!(env!("TINY_LAW"));
const ERRORS:[&str;12]=["","owner","site never reached","interleaving never reached","device unrestored","close","wrong reason","early stop","wrong stop","unbounded loss","no recovery","replacement bound"];

fn main(){
    let sites=[Surface,Support,Chain,FirstAcquire,FirstPresent,LaterAcquire,LaterPresent,Resize];
    let times=[Plain,DeviceLoss,Close,Screenshot,SizeEvent];
    let mut seed=74539u32;
    let mut random=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
    let mut seen=[false;12];
    for i in 0..std::env::var("N").unwrap().parse::<usize>().unwrap(){
        let site=sites[i%8];
        let during=times[(i/8)%5];
        let limit=(i/40)%7;
        let case=Case{site,during,losses:(limit!=0).then_some(limit)};
        let mut t=Trace::new(case);
        let mut gpu=Gpu{device:VulkanDevice(0)};
        let mut events=[0u32;48];
        let mut faults=[0u8;48];
        for (turn,id) in events.iter_mut().enumerate(){
            t.turn=turn;
            gpu.device.0=0;
            *id=if i==0 {0} else {match random()%9 {0=>u32::MAX,1..=4=>1+random()%5,_=>0}};
            match *id {0=>t.before_frame(&mut gpu).unwrap(),u32::MAX=>t.shown(),v=>t.attach(v as usize,&mut gpu.device)}
            faults[turn]=gpu.device.0 as u8;
        }
        let gap=if t.shortest_gap==usize::MAX {u32::MAX} else {(t.shortest_gap/TURN_MS) as u32};
        let delay=t.recoveries.iter().map(|(a,b)|b-a).max().unwrap_or(0);
        let pending=t.last_fault.map_or(0,|x|x+1);
        let expected=[t.losses,t.episode,t.longest,gap as usize,t.attempts.len(),t.recoveries.len(),delay,pending,t.interleaved as usize,t.shown_on_layer as usize];
        #[cfg(linked)] {
            let mut actual=[255u8;48];
            let d=ffi::gns_drive(site as u32,during as u32,limit as u32,&events,&mut actual).unwrap();
            assert_eq!(faults,actual,"case {i}: {events:?}");
            let row=[d.losses,d.episode,d.longest,d.gap,d.attempts,d.recovered,d.max_delay,d.pending,d.interleaved as u32,d.shown as u32];
            assert_eq!(expected,row.map(|x|x as usize),"case {i}: {events:?}");
        }
        t.requests=3;
        t.retired=vec![2,0,3,1];
        t.pictures=1;
        t.restored=true;
        t.interleaved=true;
        t.losses=limit.max(1);
        t.recoveries=vec![(0,1),(2,34)];
        t.last_fault=None;
        t.longest=8;
        t.episode=3;
        t.turn=125;
        let mut end=if during==Close {1} else if limit==0 {2} else {0};
        match (i/280)%20 {
            1=>t.retired[1]=2,2=>t.losses=0,3=>t.interleaved=false,4=>t.restored=false,
            5=>t.turn=300,6=>end=3,7=>t.turn=124,8=>end=2,9=>end=0,
            10=>t.recoveries.clear(),11=>t.longest=9,12=>t.episode=2,13=>t.turn=156,
            14=>t.turn=157,15=>t.pictures=0,16=>t.last_fault=Some(92),
            17=>t.recoveries.push((0,33)),18=>t.retired[2]=4,19=>t.requests=2,_=>{}
        }
        if i>=5600 {
            t.losses=(random()%8) as usize;
            t.turn=(random()%340) as usize;
            t.longest=(random()%12) as usize;
            t.episode=(random()%9) as usize;
            t.interleaved=random()%2==0;
            t.restored=random()%2==0;
            t.pictures=(random()%3) as usize;
            t.recoveries.truncate(random() as usize%3);
             t.last_fault=None; if random()%2==0 {t.last_fault=Some(t.turn.saturating_sub(random() as usize%60));}
            end=random()%4;
        }
        let note=match end {1=>Note::Closed(()),2=>Note::Stopped("ERROR_SURFACE_LOST_KHR fix: reopen the window".into()),3=>Note::Stopped("other".into()),_=>Note::Live};
        let code=ERRORS.iter().position(|&s|s==t.law(&note).err().unwrap_or("")).unwrap();
        seen[code]=true;
        #[cfg(linked)] {
            let q=ffi::GnsTrace{losses:t.losses as _,episode:t.episode as _,longest:t.longest as _,gap,attempts:t.attempts.len() as _,recovered:t.recoveries.len() as _,max_delay:t.recoveries.iter().map(|(a,b)|b-a).max().unwrap_or(0) as _,pending:t.last_fault.map_or(0,|x|x+1) as _,interleaved:t.interleaved,shown:t.shown_on_layer};
            let mut retired=t.retired.iter().map(|&n|n as u32).collect::<Vec<_>>();
            let result=ffi::gns_law(&q,site as _,during as _,limit as _,t.turn as _,end,t.requests as _,t.pictures as _,t.restored,&mut retired).unwrap();
            assert_eq!(result,code as u32,"case {i}: {case:?}, end {end}, owners {:?}",t.retired);
        }
    }
    assert!(seen.iter().all(|x|*x),"{seen:?}");
    println!("{}",std::env::var("N").unwrap());
}
