use super::*;
use exact_game_core::Tick;
use std::collections::BTreeMap;
use FeedbackChannel::*;
fn sample(events:&[(u8,u64,u8)],responses:&[(u8,u64,FeedbackChannel)],window:u64,
          policy:&[(u8,Vec<FeedbackChannel>)]){
    let mut coverage=FeedbackCoverage::<u8>::default();
    let names=["*","step","light","water_plant","harvest"];
    let mut data=window.to_le_bytes().to_vec();
    data.push(u8::try_from(events.len()).expect("length exceeds field width"));
    data.push(u8::try_from(responses.len()).expect("length exceeds field width"));
    for &(cause,tick,event) in events {
        coverage.record_event_for(cause,Tick(tick),names[event as usize]);
        data.push(cause);
        data.extend(tick.to_le_bytes());
        data.push(event);
    }
    for &(cause,tick,ch) in responses {
        coverage.record_response_for(cause,Tick(tick),ch);
        data.push(cause);
        data.extend(tick.to_le_bytes());
        data.push(ch as u8);
    }
    let map:BTreeMap<_,_>=policy.iter().map(|(id,chs)|(names[*id as usize].to_string(),chs.clone())).collect();
    let gaps=coverage.check(window,&map).err().unwrap_or_default();
    for item in coverage.report(window) {
        let named=map.get(&item.event);
        let default=map.get("*");
        let missing=gaps.iter().find(|g|g.event==item.event && g.tick==item.tick && g.cause==item.cause);
        data.push(named.is_some() as u8);
        for set in [named,default,Some(&item.answered_by),missing.map(|g|&g.missing)]{
            let list=set.map_or(&[][..],Vec::as_slice);
            data.push(u8::try_from(list.len()).expect("length exceeds field width"));
            data.extend(list.iter().map(|&ch|ch as u8));
        }
    }
    vector("feedback",&data);
}
pub fn vectors(){
    let mut r=vec![(1,10,AudioCue),(2,12,LookDelta),(2,9,AudioCue),(2,13,AudioCue)];
    for _ in 0..2 {
        sample(&[(1,9,1),(2,10,2)],&r,2,&[(0,vec![AudioCue])]);
        r.push((2,12,AudioCue));
    }
    sample(&[(0,10,3),(0,30,4)],&[(0,10,LookDelta),(0,11,AudioCue),(0,31,HudDelta)],3,
           &[(3,vec![LookDelta,AudioCue]),(4,vec![HudDelta,AudioCue])]);
    for w in [0,1,5,u64::MAX] {
        sample(&[(0,u64::MAX-1,1),(0,5,2)],&[(0,u64::MAX,CameraDelta),(0,5,HudDelta),(0,5,HudDelta),(1,5,AudioCue)],w,
               &[(0,vec![CameraDelta,AudioCue,AudioCue]),(1,vec![])]);
    }
}
