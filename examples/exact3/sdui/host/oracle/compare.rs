#![allow(unused)]
use exact_sdui_host::*;
use exact_sdui_wire::{NumFmt,SeriesPoint,WireError};
mod k { include!(concat!(env!("SH_ABI"),"/host.rs")); }
#[link(name="host",kind="static")]
unsafe extern "C" {}
mod bridge { /*bridge*/ }
mod projection {
    use exact_core::{SlotId,sub_arena::SubArenaId};
    use exact_sdui_host::*;
    use exact_sdui_wire::{NodeKind,NumFmt,WireError};
    /*project*/
    /*history*/
    pub fn retained(sc:&ProjectedScene,prev:Option<&ProjectedScene>,since:u32)
            ->(Vec<u8>,Result<Vec<u8>,WireError>) {
        let mut h=SceneLoan::empty();
        if let Some(p)=prev {
            h.publish(sc).unwrap();
            h.publish(p).unwrap();
        }
        h.publish(sc).unwrap();
        (h.export(false,0).unwrap(),h.export(true,since))
    }
    pub fn encode_previous(sc:&ProjectedScene,prev:&ProjectedScene,since:u32)->Result<Vec<u8>,WireError>{
        encode(sc,Some(prev),since)
    }
    pub fn written(sc:&ProjectedScene,prev:Option<&ProjectedScene>,since:u32)
            ->(Vec<u8>,Result<Vec<u8>,WireError>) {
        (json(sc),encode(sc,prev,since))
    }
    pub fn check(input:&[u8],t:&mut [u64])->bool{
        let r=ProjectedScene::from_prj1_bytes(input);
        let status=k::sh_prj_decode(input,t).unwrap();
        assert_eq!(status as u32,r.as_ref().err().map_or(0,|e|e.clone() as u32+1),"{input:?}");
        let Ok((delta,scene))=r else{return false};
        assert_eq!((status>>32) as usize,scene.nodes.len());
        assert_eq!(t[..5],[scene.arena_id.0 as u64,if scene.profile=="first_party"{1}else{2},
            scene.skeleton_id,scene.revision as _,if delta{2}else{1}]);
        for (a,node) in t[5..].chunks_exact(29).zip(scene.nodes.iter()){
            let mut x=vec![];
            let mut bytes=vec![];
            pack_node(node,&mut bytes,&mut x).unwrap();
            for j in 0..29 {
                if j==5 {continue}
                if matches!(j,7|8|9|12|13|18|19|27) && x[j]!=NIL {
                    assert_eq!(span(input,a[j]),span(&bytes,x[j]),"{input:?}");
                } else if !matches!(j,10|15|16|17) || x[j]!=NIL {assert_eq!(a[j],x[j],"column {j} input {input:?}");}
            }
        }
        true
    }
}
fn sample(seed:&mut u64)->usize{
    *seed^=*seed<<13;
    *seed^=*seed>>7;
    *seed^=*seed<<17;
    *seed as usize
}
fn vary<'a>(seed:&mut u64,start:&[u8],v:&'a mut Vec<u8>)->&'a [u8]{
    v.clear();
    v.extend_from_slice(start);
    for _ in 0..1+sample(seed)%3 {
        let i=sample(seed)%v.len();
        v[i]^=sample(seed) as u8;
    }
    match sample(seed)%8 {
        0=>v.truncate(sample(seed)%v.len()),
        1=>v.extend(sample(seed).to_le_bytes()),
        2=>v.fill(sample(seed) as u8),
        _=>()
    }
    v
}
fn verify(r:Result<Vec<u8>,WireError>,a:u64,b:&[u8],input:&[u8])->bool{
    match r {
        Ok(bytes)=>{assert_eq!(a,(bytes.len() as u64)<<32,"{input:?}");assert_eq!(&b[..bytes.len()],bytes,"{input:?}");true}
        Err(e)=>{assert_eq!(a,e as u64+1,"{input:?}");false}
    }
}
fn main(){
    writers::compare_outputs();
    check_slot_storage();
    check_loans();
    let mut seed=0x1222facecafe;
    let mut tmp=vec![];
    let mut rows=vec![0;4096*29+5];
    let mut dst=vec![0;65536];
    let mut ok=[0;4];
    let primary=[PRJ,SDV,DGL,MATH];
    let sets=[PRJ_ALL,SDV_ALL,DGL_ALL,MATH_ALL];
    let sizes=sets.map(|v|v.len());
    let extra=32*sizes.iter().max().unwrap();
    let mut spread=0x53eeda11;
    for i in 0..1000000+extra {
        let input=|k:usize|if i<1000000 {primary[k]}else{sets[k][(i-1000000)%sizes[k]]};
        let random=if i<1000000 {&mut seed}else{&mut spread};
        let b=vary(random,input(0),&mut tmp);
        ok[0]+=projection::check(b,&mut rows) as usize;
        let b=vary(random,input(1),&mut tmp);
        let r=decode_sdv1(b);
        let status=k::sh_sdv_decode(b,&mut rows).unwrap();
        assert_eq!(status,r.as_ref().err().map_or(0,|e|e.clone() as u32+1),"{b:?}");
        if let Ok(s)=r {
            let n=rows[3] as usize;
            assert_eq!(n,s.runs.len());
            let a=k::sh_sdv_encode(rows[0] as _,rows[1] as _,bridge::span(b,rows[2]),b,&rows[4..4+7*n],&mut dst).unwrap();
            ok[1]+=verify(encode_sdv1(&s),a,&dst,b) as usize;
        }
        let b=vary(random,input(2),&mut tmp);
        let wire=&[0;6];
        ok[2]+=verify(lower_diagram_leaf(wire,Some(b)),k::sh_diagram(wire,b,true,&mut dst).unwrap(),&dst,b) as usize;
        let b=vary(random,input(3),&mut tmp);
        let bold=i%2==0;
        ok[3]+=verify(lower_math_leaf(b,18.,bold),k::sh_math(b,18.,bold,&mut dst).unwrap(),&dst,b) as usize;
        if i==999999 {
            println!("PRJ1 SDV1 DGL1 math 1000000 each seed 0x1222facecafe accepted {ok:?}");
            ok=[0;4];
        }
    }
    println!("additional fixture mutations {extra} each seed 0x53eeda11 unique seeds {sizes:?} accepted {ok:?}");
    for (name,std,portable,laser) in [
        ("sin",f64::sin as fn(f64)->f64,libm::sin as fn(f64)->f64,k::base_sin as fn(u64)->_),
        ("cos",f64::cos,libm::cos,k::base_cos),
        ("tan",f64::tan,libm::tan,k::base_tan)]{
        let (mut changed,mut max)=(0,0);
        for x in [f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(0x7ff0000000000042)] {
            let a=f64::from_bits(laser(x.to_bits()).unwrap());
            let b=portable(x);
            assert!(a.is_nan() && b.is_nan(),"{name} {x:?}");
        }
        for _ in 0..65536{
            let x=sample(&mut seed) as f64/u64::MAX as f64*8.-2.;
            let y=portable(x).to_bits();
            assert_eq!(laser(x.to_bits()).unwrap(),y);
            let ulp=std(x).to_bits().abs_diff(y);
            if ulp!=0{changed+=1;max=max.max(ulp);}
        }
        println!("{name} 65536 libm bit matches, platform differences {changed}, max ULP {max}");
    }
    for n in 1..=120{
        let points:Vec<_>=(0..n).map(|i|SeriesPoint{x:i as f64,y:(1+sample(&mut seed)%1000) as f64}).collect();
        let p=portable::lower_chart(portable::ChartMark::Pie,9,"pie",&points,NumFmt::Plain,300.,150.).unwrap();
        let raw:Vec<_>=points.iter().flat_map(|p|[p.x.to_bits(),p.y.to_bits()]).collect();
        let (mut t,mut m,mut b)=([0;840],[0;18],vec![0;81920]);
        let result=k::sh_lower_chart(cfg!(target_arch="aarch64"),4,9,b"pie",&raw,0,300.,150.,&mut m,&mut t,&mut b,&mut dst).unwrap();
        assert_eq!(result,(p.wire.len() as u64)<<32);
        assert_eq!(p.wire,dst[..p.wire.len()]);
        let a=k::sh_hits(&t[..7*m[9] as usize],&b,&mut dst).unwrap();
        assert_eq!(p.hit_targets_wire.as_bytes(),&dst[..(a>>32) as usize]);
    }
    println!("120 portable pie records and hit strings matched");
    traces();
    grammar();
    ledgers();
}

// Run after the parser and libm comparisons so their seed sequence stays stable.
fn traces(){
    let mut seed=0x73bf99881;
    let mut region=RemoteRegion::new(exact_core::sub_arena::SubArenaId(1),42,[],[]);
    let mut state=k::ShPush{active:1,..Default::default()};
    let mut accepted=0;
    let mut handles=[0u32;128];
    let mut live=std::collections::BTreeSet::new();
    let targets:Vec<_>=(0..120).map(|i|ChartHitTarget{x:((i/3) as f32-16.)*2.,y:0.0,series_idx:0,point_idx:i,
        raw_x:0.,raw_y:0.,label:String::new()}).collect();
    let xs:Vec<_>=targets.iter().map(|x|x.x).collect();
    for i in 0..1000000 {
        let op=1+(sample(&mut seed)%3) as u32;
        let id=(i as u64/3).saturating_sub((sample(&mut seed)%8) as u64);
        let epoch=sample(&mut seed) as u64;
        let expected=match op{
            1=>region.begin_push_connection(id,epoch).err().map_or(0,|e|e as u32+1),
            2=>{region.cancel_stream(id);0}
            _=>{region.reset_push_stream();0}
        };
        if op==1 && expected==0 {accepted+=1;}
        assert_eq!(k::sh_connect(op,id,epoch,state.active,state.generation,false,0,&mut state).unwrap(),expected);
        assert_eq!((state.active,state.generation),(region.active_stream_id,region.active_stream_gen));
        let key=(sample(&mut seed)%128) as u32;
        let n=live.len();
        let idx=live.range(..key).count() as u32;
        let request=match op {
            1 if live.insert(key)=>2,
            2 if live.remove(&key)=>3,
            _=>live.contains(&key) as u64
        };
        assert_eq!(k::sh_index(key,n as _,op%3,&mut handles).unwrap(),if request!=0 {(request<<32)|idx as u64}else{0});
        assert_eq!(k::sh_lookup(key,live.len() as _,&handles).unwrap(),if live.contains(&key){idx}else{u32::MAX});
        let p=if i%2==0 {f32::from_bits(sample(&mut seed) as u32)}else{(sample(&mut seed)%1200) as f32/10.-60.};
        let size=sample(&mut seed)%121;
        let want=scrub_nearest(&targets[..size],p).map_or(u32::MAX,|x|x.point_idx);
        assert_eq!(k::sh_scrub(&xs[..size],p).unwrap(),want);
    }
    println!("1000000 stream requests ({accepted} successful begins), 1000000 handle updates and lookups, 1000000 scrub queries matched seed 0x73bf99881");
}
