const MAX:f64=9007199254740991.;
mod exact_core_plan {pub const MAX_CLOCK:f64=super::MAX;}
struct Deadline {at_ms:f64,now_ms:f64}
fn deadline(first:Deadline,by_ms:Option<f64>)->Option<f64>{
    // RUST_DEADLINE
    Some(end)
}
fn clocks()->usize{
    let mut count=0;
    let values=std::hint::black_box([0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,
        f64::from_bits(1),-1.,1.,MAX,MAX+1.,-f64::NAN,0.5,3.,f64::MAX,
        f64::MIN_POSITIVE,-f64::from_bits(1),-1e300,1e300]);
    for &at in &values{
        for &now in &values{
            for &sample in &values{
                let bits=|v:f64|if v.is_nan(){f64::NAN.to_bits()}else{v.to_bits()};
                let first=Deadline{at_ms:at,now_ms:now};
                for by in [true,false]{
                    for live in [false,true] {
                        let want=if !by && live {None}else{
                            deadline(Deadline{at_ms:at,now_ms:now},by.then_some(sample))
                        };
                        let mut result=19.;
                        let found=k::ce_clock_due(at,now,sample,by,live,ce_ordered_max(),&mut result).unwrap();
                        assert_eq!(found.then_some(bits(result)),want.map(bits),"seek {at:?} {now:?} {sample:?} {by} {live}");
                        if !found {assert_eq!(result,19.);}
                    }
                    assert_eq!(bits(k::ce_data_firing(at,sample,by).unwrap()),bits(by.then_some(sample).unwrap_or(at)));
                }
                let end=now.max(sample);
                let seek=if at>end {None} else {Some(bits(end))};
                let mut through=19.;
                let found=k::ce_data_seek(at,now,sample,ce_ordered_max(),&mut through).unwrap();
                assert_eq!(found.then_some(bits(through)),seek,"through {at:?} {now:?} {sample:?}");
                if !found {assert_eq!(through,19.);}
                assert_eq!(bits(k::ce_clock_due_armed(now,sample,true,ce_ordered_min()).unwrap()),bits(now.min(sample)),"armed {now:?} {sample:?}");
                assert_eq!(bits(k::ce_data_advance(at,now).unwrap()),bits((at-now).max(0.)),"advance {at:?} {now:?}");
                assert_eq!(k::ce_data_accept_live(false,false,0,at,now).unwrap(),(at..=MAX).contains(&now));
                let arrival_ms=at;
                let live=if (first.now_ms..=MAX).contains(&sample){sample}else{first.now_ms};
                assert_eq!(bits(k::ce_live_due(at,sample,now,ce_ordered_min()).unwrap()),bits(arrival_ms.min(live)),"live {at:?} {sample:?} {now:?}");
                assert_eq!(k::ce_data_due_around_reply(at,now,2).unwrap(),at<=now);
                let scheduled=(at<=now).then_some(at);
                let stale=scheduled!=Some(sample);
                assert_eq!(k::ce_data_replay_clock(true,true,at,now,sample).unwrap(),if stale {6}else{0});
                for (n,live) in [(0,false),(0,true),(1,true),(2,true),(3,true)] {
                    let samples=&[now,at,sample][..n];
                    let want=if !live {Some([now;3])}else if let [start,..,end]=samples {
                        Some([at,*start,*end])
                    }else{None};
                    let mut times=[0;3];
                    let status=k::ce_data_replay_times(&mut times,live,n as u64,now.to_bits(),at.to_bits(),
                        samples.first().map_or(0,|x|x.to_bits()),samples.last().map_or(0,|x|x.to_bits())).unwrap();
                    assert_eq!(status,if want.is_some(){0}else{6});
                    assert_eq!(times.map(f64::from_bits).map(bits),want.unwrap_or_default().map(bits));
                }
                count+=1;
            }
        }
    }
    count
}
