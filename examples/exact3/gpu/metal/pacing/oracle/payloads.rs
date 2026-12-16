mod payload {
    include!("abi/gm_pacing_store.rs");
}
mod ranges {
    include!("abi/gm_pacing.rs");
}
fn payloads(limit: usize) -> usize {
    let mut rng=0xb65a9d67eadcaf01_u64;
    let mut next=|| {
        rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        rng
    };
    let float=[0_u32,1<<31,1,0x7f800000,0xff800000,0x7fc0a123,0x3f800000,0x40000000];
    let times=[0_u64,1<<63,1,0x7ff0000000000000,0xfff0000000000000,0x7ff8123400000001];
    let shared=Shared::default();
    let mut cell=payload::GmPacingCell::default();
    let mut count=0;
    for i in 0..limit {
        let bits=if i<16 {float[i/2]} else {next() as u32};
        let present=i%2==0;
        let rate=f32::from_bits(bits);
        let reference=frame_rate(present.then_some(rate));
        let mut range=[1;3];
        assert_eq!(ranges::gm_pacing_rate(present,bits,&mut range).unwrap(),3);
        assert_eq!(range,[reference.minimum,reference.maximum,reference.preferred].map(f32::to_bits),"rate {bits:#x}");
        let valid=validate_latency(rate);
        assert_eq!(ranges::gm_pacing_latency(bits).unwrap(),valid.is_ok(),"latency {bits:#x}");
        if let Ok(x)=valid { assert_eq!(x.to_bits(),bits); }
        let mut words=|| if i<times.len() {times[i]} else {next()};
        let mut loan=payload::GmUpdate {
            serial: words(), arrived_bits: words(), target_bits: words(),
            presentation_bits: words(), drawable_id: words() as usize as u64,
        };
        let mut input=loan;
        let update=DisplayUpdate {
            serial: loan.serial, arrived: f64::from_bits(loan.arrived_bits),
            target: f64::from_bits(loan.target_bits),
            target_presentation: f64::from_bits(loan.presentation_bits),
            drawable_id: loan.drawable_id as usize,
        };
        let drawable=present.then_some(ffi::SendDrawable(None));
        assert!(!shared.deliver(drawable,update,0));
        let actual=shared.slot().pending.take().unwrap();
        input.serial=actual.update.serial;
        assert_eq!(payload::gm_pacing_exchange(&mut cell,&mut loan,2,input.serial,present).unwrap(),0);
        assert_eq!(payload::gm_pacing_exchange(&mut cell,&mut loan,0,0,false).unwrap(),
                   if actual.drawable.is_some() {2} else {1});
        assert_eq!(loan,input,"pending update {i}");
        assert_eq!(loan.arrived_bits,actual.update.arrived.to_bits());
        assert_eq!(loan.target_bits,actual.update.target.to_bits());
        assert_eq!(loan.presentation_bits,actual.update.target_presentation.to_bits());
        assert_eq!(loan.drawable_id,actual.update.drawable_id as u64);
        count+=1;
    }
    count
}

mod mail {
    include!("abi/gm_pacing_jobs.rs");
}
// Job carries the original raw binary32 values. Both SDK branches
// receive a rate, and only the Metal branch receives latency.
fn messages(limit: usize) -> usize {
    let special=[0u32,1<<31,1,0x7f800000,0xff800000,0x7fc01234,0xffc05678];
    let mut rng=0xb39a98ecu32;
    let mut count=0;
    for i in 0..limit {
        rng=rng.wrapping_mul(1103515245).wrapping_add(12345);
        let word=|i:usize,r:u32| special.get(i/16).copied().unwrap_or(r);
        let rate=f32::from_bits(word(i,rng));
        let latency=f32::from_bits(word(i,rng.rotate_left(17)));
        let has_rate=i&1!=0;
        let has_latency=i&2!=0;
        let ca=i&4!=0;
        let paused=i&8!=0;
        let mut row=mail::GmLinkConfig::default();
        let action=mail::gm_link_plan(&mut row,has_rate,rate.to_bits(),has_latency,latency.to_bits(),ca,paused).unwrap();
        let actual=dispatch::original_config(has_rate.then_some(rate),has_latency.then_some(latency),ca,paused);
        assert_eq!((row.rate_bits,row.has_rate,row.latency_bits,row.has_latency,action,row.paused),actual,"plan {i}");
        for (kind,present,bits) in [(2,has_rate,rate.to_bits()), (3,true,latency.to_bits())] {
            let mut packet=mail::GmLinkJob::default();
            let status=mail::gm_link_post(&mut packet,kind,present,bits,true).unwrap();
            assert_eq!(status,0);
            assert_eq!((packet.kind,packet.present,packet.value_bits,packet.reply),
                       (kind,present.into(),if present {bits} else {0},1),"packet {i}");
        }
        count+=1;
    }
    count
}
