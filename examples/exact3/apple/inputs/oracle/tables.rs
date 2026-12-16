include!("abi/inputs.rs");
use ffi as k;
type Exchange=u64;
include!("tables_adapter.rs");
include!("reference.rs");
include!("clock.rs");

#[track_caller]
fn equal(x:f64,y:f64) {
    if !x.is_nan() || !y.is_nan() {assert_eq!(x.to_bits(),y.to_bits(),"{x:?} vs {y:?}")}
}
static mut SAMPLE:f64=0.;
unsafe extern "C" fn now()->f64 {SAMPLE}
fn main(){
    let special=[-0.,0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),
                 -f64::MAX,f64::MAX,-1.,1.,19.25];
    let mut ops=0;
    let mut samples=0;
    let mut zero_ties=0;
    let mut seed=987654321_u64;
    let mut next=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let mut rows=InputRows::default();
    let mut exchanges=InputExchanges::default();
    let mut reference=std::collections::BTreeMap::new();
    let mut tickets=std::collections::BTreeMap::new();
    for i in 0..100_000 {
        let node=(next()%97) as u32;
        let key=if node==0{u64::MAX}else{u64::from(node)};
        let seq=next();
        let gen=next();
        let lo=special[i%special.len()];
        let hi=special[(i/11)%special.len()];
        if next()%3==0 {
            assert_eq!(exchanges.remove(&key),tickets.remove(&key));
        } else {
            tickets.insert(key,gen);
            exchanges.insert(key,gen);
        }
        if next()%23==0 {
            reference.retain(|_,&mut (_,s,_,_)|s>seq);
            rows.acknowledge(seq);
        } else {
            reference.insert(node,(gen,seq,lo,hi));
            rows.put(node.into(),gen,seq,lo,hi);
        }
        assert_eq!(rows.0.len(),reference.len());
        for ((node,(g,s,a,b)),r) in reference.iter().zip(&rows.0){
            assert_eq!((u64::from(*node),*g,*s),(r.key,r.generation,r.sequence));
            assert_eq!((a.to_bits(),b.to_bits()),(r.lo.to_bits(),r.hi.to_bits()));
        }
        assert_eq!(rows.get(&node).map(|x|x.to_bits()),reference.get(&node).map(|t|t.2.to_bits()));
        assert_eq!(rows.interval(node).map(|t|t.1.to_bits()),reference.get(&node).map(|t|t.3.to_bits()));
        ops+=1;
    }
    for (key,v) in tickets {assert_eq!(exchanges.remove(&key),Some(v))}
    assert!(exchanges.0.is_empty());
    let mut ties=0;
    for line in include_str!("zeros.tsv").lines() {
        let parts=line.split_whitespace().map(|s|s.parse::<u64>().unwrap()).collect::<Vec<_>>();
        let [x,y,_,maximum]=parts[..] else {panic!("invalid zero probe row")};
        let sample=k::ai_sample(f64::from_bits(y),f64::from_bits(x),0.,false,cfg!(target_arch="aarch64")).unwrap();
        assert_eq!(sample.to_bits(),maximum,"raw={x:x}, last={y:x}");
        ties+=1;
    }
    assert_eq!(ties,4);
    let mut clock=SharedClock::new();
    clock.now_fn=Some(now);
    for a in special {for b in special {for c in special {
        let (first,second)=arm(Some(Deadline{at_ms:a,tolerance_ms:b,now_ms:0.}),c).unwrap();
        let mut result=[0;2];
        assert!(k::ai_arm(true,a,b,c,&mut result).unwrap());
        equal(first,f64::from_bits(result[0]));
        equal(second,f64::from_bits(result[1]));
        for aligned in [true,false] {
            clock.host_origin=aligned.then_some(c);
            clock.last_ms=a;
            unsafe {SAMPLE=b}
            equal(clock.sample(),k::ai_sample(a,b,c,aligned,cfg!(target_arch="aarch64")).unwrap());
            // Exercise the audited x86-64 rule even when the host is ARM.
            // Compare bits for every zero tie in the same input grid.
            let raw=if aligned {b-c} else {b};
            if a==0. && raw==0. {
                equal(a,k::ai_sample(a,b,c,aligned,false).unwrap());
                let expected=if a.is_sign_negative() && raw.is_sign_negative(){-0.}else{0.};
                equal(expected,k::ai_sample(a,b,c,aligned,true).unwrap());
                zero_ties+=1;
            }
            equal(clock.to_host_ms(b),k::ai_translate(b,c,aligned,true).unwrap());
            equal(clock.to_engine_ms(b),k::ai_translate(b,c,aligned,false).unwrap());
            samples+=1;
        }
    }}}
    assert!(zero_ties>0);
    println!("{ops} {samples}");
}
