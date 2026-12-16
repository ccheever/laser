#![allow(dead_code)]
use exact_game_core::math::{Pose,Quat,Vec3};
mod geometry;
mod cell;
mod k { include!("abi/unit.rs"); }
use geometry::{Box3,Planes,morton,world};
include!("stock.rs");
include!("arrivals.rs");
include!("routes.rs");

fn bits(b: Box3) -> [u32;6] {
    [b.lo.x,b.lo.y,b.lo.z,b.hi.x,b.hi.y,b.hi.z].map(f32::to_bits)
}
fn raw(b: Box3) -> k::RcBox3 {
    let [lo_x,lo_y,lo_z,hi_x,hi_y,hi_z]=bits(b);
    k::RcBox3{lo_x,lo_y,lo_z,hi_x,hi_y,hi_z}
}
fn words(b: k::RcBox3) -> [u32;6] {
    [b.lo_x,b.lo_y,b.lo_z,b.hi_x,b.hi_y,b.hi_z]
}
fn pose(x: &[u32]) -> Pose {
    let f=|i:usize| f32::from_bits(x[i]);
    Pose {translation:Vec3::new(f(0),f(1),f(2)),
          rotation:Quat{x:f(3),y:f(4),z:f(5),w:f(6)},scale:Vec3::new(f(7),f(8),f(9))}
}
fn sample(x: &[u32]) -> Box3 {
    let f=|i:usize| f32::from_bits(x[i]);
    Box3{lo:Vec3::new(f(0),f(1),f(2)),hi:Vec3::new(f(3),f(4),f(5))}
}
fn check32(x: &[u32],y: &[u32]) {
    assert_eq!(x.len(),y.len());
    for (&l,&r) in x.iter().zip(y) {
        if l!=r { assert!(f32::from_bits(l).is_nan() && f32::from_bits(r).is_nan(),"{l:x} vs {r:x}"); }
    }
}
fn fit(expect: Option<Box3>,actual:k::RcBox3) {
    assert_eq!(expect.is_some(), k::rc_box_valid(&actual).unwrap());
    if let Some(b)=expect { assert_eq!(bits(b),words(actual)); }
}
fn rows(i:u32, seed:u32, m:&[f32;16], planes:&[u64;54]) {
    let n=1+seed%8;
    let mut boxes=Boxes::default();
    let mut head=k::RcSpatialHead::default();
    let mut dirty=[0;2];
    let mut len=0;
    for id in [None,Some(i)] {
        boxes.touch(0,id);
        let changed=k::rc_spatial_mark(&mut head,0,1,id.unwrap_or(u32::MAX),false,&mut dirty,len).unwrap();
        assert_eq!(changed>>32,1);
        len=changed as u32;
    }
    assert_eq!(boxes.drain(),dirty[..len as usize]);
    assert_eq!(k::rc_spatial_mark(&mut head,0,1,0,true,&mut [],0).unwrap(),(1u64<<32)|u64::from(boxes.clean(0).unwrap()));
    assert_eq!(head.dirty,0);
    let bound=|j:u32| {
        let p=Vec3::new(((seed>>(j*2))&7) as f32-3.,0.,0.5);
        ((seed>>j)&3!=0).then_some(Box3{lo:p,hi:p})
    };
    let mut samples=[k::RcSpatialBand::default();8];
    let entries: Vec<_>=(0..n).map(|j|{
        let sort=u64::from(j/(1+(seed>>8)%4))<<31|u64::from(seed&0x7fffffff);
        let b=bound(j);
        samples[j as usize]=k::RcSpatialBand{key:k::rc_band_key(sort).unwrap(),end:0,
            present:b.is_some() as u32,bounds:b.map(raw).unwrap_or_default()};
        Entry((sort,),j)
    }).collect();
    boxes.refit(0,&entries,bound);
    let count=k::rc_spatial_compact(&mut samples,n,cfg!(target_arch="aarch64")).unwrap();
    let chunk=&boxes.chunks[0];
    assert_eq!(count as usize,1+chunk.rest.len());
    for (j,band) in std::iter::once(&chunk.first).chain(chunk.rest.iter()).enumerate() {
        let r=samples[j];
        assert_eq!((band.key,band.end,band.bounds.is_some()),(r.key,r.end,r.present!=0));
        if let Some(b)=band.bounds {assert_eq!(bits(b),words(r.bounds));}
    }
    let a=(seed>>12)%n;
    let b=a+1+(seed>>18)%(n-a);
    let mut spans=vec![(a,b)];
    boxes.filter(&mut spans,&Planes::new(m));
    let mut out=[0;16];
    let result=k::rc_spatial_filter(&samples,count,a,b,a,planes,&mut out).unwrap();
    assert_eq!(result as usize & 0xffffffff,spans.len()+1);
    #[cfg(debug_assertions)]
    assert_eq!(result>>32,boxes.filter_work.get()[0]);
    for (j,(lo,hi)) in spans.into_iter().enumerate(){assert_eq!((lo,hi),(out[2*j],out[2*j+1]));}
}
fn compare(i:u32,seed:u32,x:[u32;50]) {
    let b=sample(&x);
    let other=sample(&x[6..]);
    let mut union=b;
    union.union(other);
    check32(&bits(union),&words(k::rc_box_union(&raw(b),&raw(other),cfg!(target_arch="aarch64")).unwrap()));
    assert_eq!(b.valid(),k::rc_box_valid(&raw(b)).unwrap());
    let pair=&x[12..32];
    let zbits=&pair[10..];
    let a=pose(pair);
    let z=pose(zbits);
    let w=f32::from_bits(x[32]);
    assert_eq!(w.is_finite()&&w>0.,k::rc_width(x[32]).unwrap());
    assert_eq!(morton(a.translation,f32::from_bits(x[33]),w),
               k::rc_morton(x[12],x[13],x[14],x[33],x[32]).unwrap());
    let grid=cell::Grid::new(w);
    let key=k::rc_grid_key(&raw(b),zbits,x[32]).unwrap();
    assert_eq!(grid.key(b,z),key as u32);
    #[cfg(debug_assertions)]
    assert_eq!(grid.radii.replace(0),key>>32);
    let mut dst=[0;21];
    assert!(k::rc_place_cell(&raw(b),pair,x[32],&mut dst).unwrap());
    let expect=grid.place(b,(a,z));
    assert_eq!((expect.code,expect.cell.is_some(),expect.settle),(dst[0],dst[1]!=0,dst[2]!=0));
    #[cfg(debug_assertions)]
    assert_eq!(grid.radii.get(),u64::from(dst[3]));
    if let Some(c)=expect.cell {
        check32(&c.words()[..9], &dst[4..13]);
        assert_eq!(&c.words()[9..], &dst[13..15]);
    }
    let safe=cell::Grid::new(16.).place(Box3{lo:-Vec3::ONE,hi:Vec3::ONE},(Pose::IDENTITY,Pose::IDENTITY));
    let c=expect.cell.or(safe.cell).unwrap();
    assert_eq!(c.contains(&a),k::rc_cell_contains(&c.words(),&pair[..10]).unwrap());
    fit(expect.bounds,raw(sample(&dst[15..])));
    fit(world(b,(a,z)),k::rc_world_box(&raw(b),pair).unwrap());
    let matrix:[u32;16]=x[34..].try_into().unwrap();
    let m=matrix.map(f32::from_bits);
    let p=Planes::new(&m);
    let mut planes=[0;54];
    assert!(k::rc_planes(&matrix,&mut planes).unwrap());
    for (l,r) in p.words().chunks_exact(2).zip(planes) {
        let l=u64::from(l[0])|(u64::from(l[1])<<32);
        assert!(l==r || (f64::from_bits(l).is_nan() && f64::from_bits(r).is_nan()));
    }
    assert_eq!(p.outside(b),k::rc_outside(&planes,&raw(b)).unwrap());
    let bytes=seed.to_le_bytes();
    assert_eq!(u32::from_le_bytes(bytes),k::rc_spatial_entry(0,0,0,&bytes).unwrap().slot);
    rows(i,seed,&m,&planes);
    arrival(i,seed,b,other);
    routing::compare(seed,i,b);
}
fn main() {
    let count:u32=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed=0x3f12a7d5u32;
    let mut done=0;
    let special=[0,0x80000000,1,0x80000001,0x7f800000,0xff800000,0x7fc12345,0x7f7fffff,0x00800000];
    for i in 0..count {
        let mut x=[0;50];
        for t in &mut x {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *t=((seed as i32) as f32 / 536870912.).to_bits();
        }
        for j in [0,6] {
            for k in 0..3 {
                x[j+k] |= 0x80000000;
                x[j+3+k] &= 0x7fffffff;
            }
        }
        if i%3!=2 {
            x[32]=16f32.to_bits();
            x[29..32].fill(1f32.to_bits());
        }
        if i%4==0 { x.copy_within(12..22,22); }
        let field=i as usize%50;
        if i<450 || i%3==0 { x[field]=special[(i as usize/50)%special.len()]; }
        else if i%7==0 { x[field]=seed; }
        let result=std::panic::catch_unwind(||compare(i,seed,x));
        if let Err(e)=result {
            eprintln!("first mismatch i={i} seed={seed} bits={x:x?}");
            std::panic::resume_unwind(e);
        }
        done+=1;
    }
    println!("{{\"placement\":{done},\"contains\":{done},\"key\":{done},\"morton\":{done},\"world\":{done},\"union\":{done},\"planes\":{done},\"outside\":{done},\"mirror_le\":{done},\"observer\":{done},\"arrival\":{done},\"routing\":{done}}}");
}
