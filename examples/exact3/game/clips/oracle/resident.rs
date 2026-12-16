// Build the same draft and library through the unmodified public APIs and
// through the resident K rows. Keep the first refusal's nested code.
use super::k;
use exact_game_clips::{Clip, ClipError, ClipId, Interp, Key, Kind, Library};
use exact_game_core::data::refusal::Argument;

fn reason(e: ClipError) -> u32 {
    let mut r = &e.0.data;
    while let Some(Argument::Nested(child)) = r.arguments.last() { r = child; }
    r.code[1..].parse().unwrap()
}

pub fn compare() -> (usize, usize, usize) {
    let mut seed = 0xfaced123u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let (mut drafts, mut ok, mut directories) = (0, 0, 0);
    let special = [0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc01234, 1, 0x7f7fffff];
    for i in 0..100_000 {
        let x = next();
        let mut lanes = [0.;12];
        lanes[i%12] = f32::from_bits(if i%2 == 0 {special[(i/12)%special.len()]} else {next()});
        let [x0,y,z,w,ox,oy,oz,ow,ix,iy,iz,iw] = lanes;
        let interp = Interp::Cubic { out:[ox,oy,oz,ow], into:[ix,iy,iz,iw] };
        let length = (x>>8)%17;
        let tick = x%12;
        let second = (x>>12)%16;
        let c = k::GcxChannel{start:0,size:1,kind:Kind::Colour as u32,first:0,count:2};
        let a = k::GcxKey{tick,tag:2,x:x0,y,z,w,ox,oy,oz,ow,ix,iy,iz,iw};
        let b = k::GcxKey{tick:second,..Default::default()};
        let markers = [x%8,(x>>6)%8,(x>>13)%8,(x>>18)%8];
        let mut order = [k::GcxNamed::default();4];
        assert_eq!(k::gcx_markers(&markers,&mut order).unwrap(),markers.is_sorted());
        let ticks = order.map(|m| markers[m.ordinal as usize]);
        let mut draft = Clip::build("test",length).channel("x",Kind::Colour,vec![
            Key{tick,interp,value:[x0,y,z,w]},Key::step(second,[0.;4])
        ]);
        for (j,tick) in markers.into_iter().enumerate() {draft=draft.marker(tick,&j.to_string());}
        let r = k::gcx_draft(length,&[c],b"x",&[a,b],&ticks,false,0).unwrap();
        match draft.finish() {
            Ok(clip)=>{
                assert_eq!(r.status,0,"draft {i} {x} {a:?}");
                assert_eq!(clip.markers().len(),order.len());
                for (m,o) in clip.markers().iter().zip(order) {
                    assert_eq!(m.name,o.ordinal.to_string(),"marker {i} {markers:?}");
                }
                ok+=1;
            }
            Err(e)=>assert_eq!(reason(e),r.status,"draft {i} {x} {a:?} {markers:?}"),
        }
        drafts+=1;
    }
    let names = ["", "a", "a\0b", "a/雪", "clip-be7b4a22a7740d14", "clip-a530dd7e19b682cf"];
    for i in 0..4096 {
        let mut clips=Vec::new();
        let mut pool=Vec::new();
        let mut rows=Vec::new();
        for ordinal in 0..next()%10 {
            let name=names[next() as usize%names.len()];
            rows.push(k::GcxNamed{id:ClipId::of(name).0,ordinal,start:pool.len() as u32,size:name.len() as u32});
            pool.extend_from_slice(name.as_bytes());
            clips.push(Clip::build(name,3).finish().unwrap());
        }
        let right=k::gcx_directory(&mut rows,&pool).unwrap() as usize;
        match Library::new(clips,Vec::new()) {
            Ok(lib)=>{
                assert_eq!(right,rows.len(),"directory {i} {pool:?}");
                for name in names {
                    let id=ClipId::of(name).0;
                    let found=k::gcx_named(&rows,&pool,id,name.as_bytes(),false).unwrap();
                    assert_eq!(lib.id(name).is_some(),found,"lookup {i} {pool:?} {name}");
                    if found {
                        let j=k::gcx_search(&rows,id).unwrap() as usize;
                        assert_eq!(rows[j].id,id);
                        assert_eq!(lib.clip(ClipId(id)).name(),name);
                    }
                }
            }
            Err(e)=>{
                assert!((1..rows.len()).contains(&right));
                let duplicate=k::gcx_duplicate(&rows,&pool,right as u32).unwrap();
                assert_eq!(reason(e),if duplicate {822} else {823},"directory {i} {pool:?}");
            }
        }
        directories+=1;
    }
    assert!(ok>0 && ok<drafts);
    (drafts,ok,directories)
}

pub fn spaces() -> usize {
    use exact_game_clips::Space;
    let clip=Clip::build("point",1).finish().unwrap();
    let id=clip.id();
    let ids=[k::GcxNamed{id:id.0,..Default::default()}];
    let mut count=0;
    let special=[0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),
        f32::MAX,-f32::MAX,0.000001,-0.000001,0.5,1.];
    for x in special {
        for y in special {
            for i in 0..6 {
                let mut coord=[0.,0.,1.,0.,0.,1.];
                coord[i]=x;
                coord[(i+1)%6]=y;
                for tri in [&[][..],&[[0u32,1,2]][..],&[[0,2,1],[0,1,3]][..]] {
                    let points:[_;3]=std::array::from_fn(|j|([coord[2*j],coord[2*j+1]],id));
                    let rows=points.map(|([x,y],id)|k::GcxPoint{clip:id.0,x,y});
                    let space=Space::plane("test",&points,tri);
                    let answer=Library::new(vec![clip.clone()],vec![space]).err().map_or(0,reason);
                    let r=k::gcx_admit(&rows,tri.as_flattened(),&ids).unwrap();
                    assert_eq!(answer,r.status,"space {coord:?} {tri:?}");
                    count+=1;
                }
            }
        }
    }
    count
}
