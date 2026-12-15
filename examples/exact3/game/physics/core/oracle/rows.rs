use super::*;
use exact_game_physics_core::boundary as b;
fn words(pair:&Pair)->[u32;4]{
    [pair.low.index,pair.low.generation,pair.high.index,pair.high.generation]
}
pub fn ordered(items:&mut Vec<Pair>,tmp:&mut Vec<Pair>,counts:&mut Vec<u32>){
    let src=items.iter().flat_map(words).collect::<Vec<_>>();
    b::sort_unique_pairs(items,tmp,counts);
    let expected=items.iter().flat_map(words).collect::<Vec<_>>();
    println!("pc_pairs_test(src: b\"{}\", expected: b\"{}\")",bytes(&src),bytes(&expected));
}
pub fn bins(m:u32,n:usize)->Option<usize>{
    let r=b::pair_bins(m,n);
    println!("pc_bins_test(m: {m}, n: {n}, expected: {})",r.unwrap_or(0));
    r
}
pub fn indices(counts:&mut Vec<u32>,bins:usize,src:Option<&[usize]>,n:usize,key:&dyn Fn(usize)->usize,dst:&mut Vec<usize>){
    let keys=(0..n).map(|i|key(i) as u32).collect::<Vec<_>>();
    b::counting_sort_indices(counts,bins,src,n,key,dst);
    let pack=|x:&[usize]|bytes(&x.iter().map(|&v|v as u32).collect::<Vec<_>>());
    println!("pc_indices_test(keys: b\"{}\", src: b\"{}\", expected: b\"{}\")",bytes(&keys),pack(src.unwrap_or_default()),pack(dst));
}
fn impact_bytes(rows:&[Impact])->String{
    bytes(&rows.iter().flat_map(|e|[e.substep,e.toi_bits,e.low.index,e.low.generation,e.high.index,e.high.generation,e.low_subshape,e.high_subshape,
        e.normal[0].to_bits(),e.normal[1].to_bits(),e.normal[2].to_bits(),e.impulse.to_bits()]).collect::<Vec<_>>())
}
pub fn impacts(events:Vec<Impact>)->Result<Impacts,StepError>{
    let src=impact_bytes(&events);
    let saved=exact_game_data::encode(&events);
    let valid=exact_game_data::decode::<Impacts>(&saved).is_ok();
    let r=Impacts::new(events);
    let (n,expected)=match &r{
        Ok(a)=>(a.len() as u32,impact_bytes(a.as_slice())),
        Err(StepError::Invalid("impact"))=>(0xfffffffe,String::new()),
        Err(StepError::Invalid("nonfinite scalar"))=>(0xfffffffd,String::new()),
        _=>unreachable!(),
    };
    println!("pc_impact_test(src: b\"{src}\", n: {n}, valid: {valid}, expected: b\"{expected}\")");
    r
}
fn id(e:EntityKey)->u64{(u64::from(e.index)<<32)|u64::from(e.generation)}
pub fn cases(){
    sorts::run();
    for n in 0..=14{
        let input=(0..n).map(|i|(17+3*i)%5).collect::<Vec<u32>>();
        let mut a=input.clone();
        let mut calls=Vec::new();
        b::sort_by(&mut a,|&x,&y|{calls.extend([x,y]);x<y});
        b::sort_unique(&mut a);
        println!("pc_heap_test(input: b\"{}\", trace: b\"{}\", expected: b\"{}\")",bytes(&input),bytes(&calls),bytes(&a));
    }
    events::run();
    for (a,b) in [(1,2),(2,1),(1,1),(u32::MAX,0)]{
        let x=EntityKey{index:a,generation:1};
        let y=EntityKey{index:b,generation:1};
        let r=Pair::new(x,y);
        let p=r.unwrap_or_default();
        println!("pc_pair_test(a: {}, b: {}, valid: {}, low: {}, high: {})",id(x),id(y),r.is_ok(),id(p.low),id(p.high));
    }
    let event=Impact{low:EntityKey::default(),high:EntityKey{index:1,generation:0},impulse:f32::MAX,..Default::default()};
    let _=impacts(vec![event;2]);
    let _=impacts(vec![event,Impact{substep:1,..event}]);
    let _=impacts(vec![Impact{toi_bits:0x80000000,..event}]);
    let old=Pair::new(EntityKey{index:0,generation:1},EntityKey{index:2,generation:1}).unwrap();
    let new=Pair{low:EntityKey{generation:2,..old.low},..old};
    let stay=Pair::new(EntityKey{index:1,generation:1},EntityKey{index:3,generation:1}).unwrap();
    let mut a=TouchingSet::default();
    let mut b=TouchingSet::default();
    for p in [old,stay]{a.0.insert(p,());}
    for p in [new,stay]{b.0.insert(p,());}
    let mut c=TouchingSet::default();
    c.0.insert(Pair{high:EntityKey{index:5,..old.high},..old},());
    c.0.insert(stay,());
    for (a,b) in [(&a,&b),(&b,&b),(&b,&a),(&a,&c),(&c,&a)]{
        let pack=|m:&TouchingSet|bytes(&m.0.iter().flat_map(|(p,_)|words(p)).collect::<Vec<_>>());
        let events=contacts(&a.0,&b.0);
        let expected=events.iter().flat_map(|c|[c.low.index,c.low.generation,c.high.index,c.high.generation,u32::from(c.phase==Phase::Ended)]).collect::<Vec<_>>();
        println!("pc_contacts_test(a: b\"{}\", b: b\"{}\", expected: b\"{}\")",pack(a),pack(b),bytes(&expected));
    }
}
