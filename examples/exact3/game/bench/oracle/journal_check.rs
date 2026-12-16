use exact_game_bench::{copies::{Placed, Stamp}, joins};
use exact_game_core::math::Pose;
use std::mem::MaybeUninit;
#[allow(unused,non_snake_case)]
mod k {include!(env!("LANE_ABI"));}
include!(env!("NOTE_SOURCE"));

fn main() {
    let mut seed=0x71ce8f91u32;
    let mut next=|| {seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed};
    let mut samples=0;
    for rows in [1,3,4,5,64,512] {
        let n=rows*3-1usize;
        let mut saved=vec![0;n.div_ceil(64)];
        let mut count=vec![0;n.div_ceil(rows)];
        let mut log=vec![k::GbSaved::default();n];
        let mut whole=vec![0;count.len()];
        for _ in 0..32 {
            let mut original=Journal{rows,saved:vec![0;saved.len()],count:vec![0;count.len()],..Default::default()};
            let mut s=k::gb_reset(&mut saved,&mut count).unwrap();
            for _ in 0..2*n {
                let index=next()%n as u32;
                let mut pose=Pose::IDENTITY;
                pose.translation.x=f32::from_bits(next());
                let stamp=Stamp{at:u64::from(next())};
                original.note(index,&Placed{pose},&stamp);
                let row=k::GbSaved{stamp:stamp.at,index,tx:pose.translation.x,qw:1.,sx:1.,sy:1.,sz:1.,..Default::default()};
                s=k::gb_record(&row,rows as u32,&s,&mut saved,&mut count,&mut log,&mut whole).unwrap();
                assert_eq!(s.status,0);
                assert_eq!(s.logged as usize,original.log.len());
                assert_eq!(s.bytes,original.bytes+original.whole.len() as u64*rows as u64*WRITTEN);
                assert_eq!(saved,original.saved);
                assert_eq!(count,original.count);
                assert_eq!(&whole[..s.promoted as usize],original.whole);
                samples+=1;
            }
            for (&(index,p,stamp),old) in original.log.iter().zip(&log) {
                assert_eq!((index,p.pose.translation.x.to_bits(),stamp.at),(old.index,old.tx.to_bits(),old.stamp));
                assert_eq!([old.qw,old.sx,old.sy,old.sz],[1.;4]);
            }
        }
    }
    let mut floats=0;
    for x in [0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),-1.,1.] {
        for i in 0..4 {
            let mut v=[0.;4]; v[i]=x;
            let [sum,x,y,z]=v;
            let (mut a,mut b,mut c)=joins::Shape::default().rows(0);
            (a.x,b.y,c.z)=(x,y,z);
            let expected=joins::read_packed(&[a],&[b],&[c]);
            let eq=|a:f32,b:f32|assert!(a.is_nan() && b.is_nan() || a.to_bits()==b.to_bits(),"{a} {b}");
            eq(k::gb_read_packed(&[x],&[y],&[z]).unwrap().total,expected);
            eq(k::gb_accumulate(sum,x,y,z).unwrap(),sum+(x+y+z));
            let mut out=[z]; let mut dest=[c];
            joins::write_packed(&[a],&[b],&mut dest);
            assert_eq!(k::gb_write_packed(&[x],&[y],&mut out).unwrap(),0);
            eq(out[0],dest[0].z);
            floats+=1;
        }
    }
    let special=[0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-1.,1.];
    for a in special {
        for b in special {
            let v=std::hint::black_box([a,b]);
            let expected=v.into_iter().fold(f64::INFINITY,f64::min);
            let answer=k::gb_least(&v).unwrap();
            assert_eq!(answer.to_bits(),expected.to_bits(),"{v:?}");
            floats+=1;
        }
    }
    println!("{samples} {floats}");
}
