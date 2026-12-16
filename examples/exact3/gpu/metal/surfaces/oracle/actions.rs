// Include only fragments from the pin and ABI declarations from the checked graph.
#[allow(dead_code,unused_imports)]
mod a {include!("abi/gm_surface_actions.rs");}
#[allow(dead_code,unused_imports)]
mod v {include!("abi/gm_view.rs");}
include!("original.rs");
fn main(){
    let limit=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let special=[0,1<<63,f64::INFINITY.to_bits(),f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_0101,0x7ff0_0000_0000_0001,1,(1<<63)|1,
        f64::MAX.to_bits(),1f64.to_bits(),u64::MAX,10f64.to_bits()];
    let mut seed=0x98c3ae29bb5e78b9u64;
    let mut rng=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let mut cases=0;
    let mut seen=[0u32;4];
    let mut matches=0usize;
    for i in 0..limit {
        let mut w:[u64;6]=std::array::from_fn(|_|rng());
        if i<special.len()*special.len(){
            let x=special[i/special.len()];
            let y=special[i%special.len()];
            w[..4].copy_from_slice(&[x,y,x,y]);
        } else {
            match i%4 {
                1=>{w[2]=w[0];w[3]=w[1];}
                2=>w[2]=w[0],
                3=>w[3]=w[1],
                _=>()
            }
        }
        if i==special.len()*special.len(){ w[..4].copy_from_slice(&[0,1<<63,1<<63,0]); }
        for j in 0..4 {
            if let Some(bit)=special.iter().position(|x|*x==w[j]) {seen[j]|=1<<bit;}
        }
        let [x,y,z,t,_,_]=w.map(f64::from_bits);
        let expected=same([x,y],[z,t]);
        let got=v::gm_surfaces_equal(x,y,z,t).unwrap();
        assert_eq!(got,expected,"size {i}: {w:x?}");
        matches+=usize::from(got);
        let mut out=[0;320];
        let n=a::gm_surfaces_mismatch(w[0],w[1],w[2] as u32,w[3] as u32,&mut out).unwrap();
        let text=mismatch(w[0] as usize,w[1] as usize,w[2] as u32,w[3] as u32);
        assert_eq!(&out[..n as usize],text.as_bytes(),"mismatch {i}: {w:x?}");
        let mut signal=a::GmSignal::default();
        let mut row=a::GmPresented::default();
        assert_eq!(a::gm_surfaces_register(&mut signal,true,w[2],true,true).unwrap(),2);
        assert_eq!(a::gm_surfaces_record(&mut signal,w[2],w[3],x.to_bits(),true,&mut row).unwrap(),3);
        assert_eq!((row.submission,row.drawable_id,row.shown_bits,row.error),(w[2],w[3],w[0],0),"signal {i}: {w:x?}");
        host_check(w);
        cases+=1;
    }
    assert!(seen.iter().all(|m|*m==(1<<special.len())-1));
    println!("{{\"cases\":{cases},\"size_equal\":{matches},\"special_bits_per_parameter\":{},\"seed\":\"98c3ae29bb5e78b9\"}}",special.len());
}
