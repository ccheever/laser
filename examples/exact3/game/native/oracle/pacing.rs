fn main(){
    let at=Instant::now();
    for (last,now) in [(None,at),(Some(at),at),(Some(at),at+REPACE/2),
        (Some(at),at+REPACE-Duration::from_millis(1)),(Some(at),at+REPACE),(Some(at+REPACE),at)]{
        println!("restart {} {} {}",last.is_some(),now.saturating_duration_since(last.unwrap_or(now)).as_secs(),restart_due(last,now));
    }
    for refresh in [None,Some(0),Some(1),Some(59_940),Some(60_000),Some(u32::MAX)] {
        let n=period_from_millihertz(refresh).unwrap_or_default().as_nanos();
        println!("period {} {n}",refresh.unwrap_or(0));
    }
    for d in [Duration::ZERO,Duration::from_nanos(1),Duration::from_nanos(u64::MAX),
        Duration::from_nanos(u64::MAX-1),Duration::from_nanos(u64::MAX)+Duration::from_nanos(1),Duration::MAX]{
        println!("nanos {} {} {}",d.as_secs(),d.subsec_nanos(),nanos(d));
    }
    let deadline=|previous:Option<Duration>,now:Duration,period:Duration|{
        let d=next_deadline(previous,now,period);
        print!("deadline {}",previous.is_some());
        for t in [previous.unwrap_or_default(),now,period,d]{
            print!(" {} {}",t.as_secs(),t.subsec_nanos());
        }
        println!();
    };
    let ns=Duration::from_nanos;
    let z=Duration::ZERO;
    let m=Duration::MAX;
    deadline(Some(ns(16_666_667)),ns(102_000_000),ns(16_666_667));
    for (a,b,c) in [(None,z,z),(None,m,ns(1)),(None,m,Duration::from_secs(1)),
        (Some(m),z,m),(Some(z),m,m),(Some(z),z,z),(Some(z),ns(15),ns(5)),
        (Some(ns(2)),ns(1),z),(Some(ns(1)),ns(1),ns(3)),(Some(ns(999_999_999)),ns(1_000_000_000),ns(2)),
        (Some(z),m-ns(1),ns(3)),(Some(m-ns(2)),m-ns(1),ns(1))]{
        deadline(a,b,c);
    }
    let mut s=29u64;
    for _ in 0..30 {
        let mut next=||{s=s.wrapping_mul(6364136223846793005).wrapping_add(1);ns(s%12_000_000_000)};
        deadline(Some(next()),next(),next());
    }
}
