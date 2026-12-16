// Appended inside the pinned geometry module in scratch. Only the
// observer is new. Rust still calls the original private mass method.
pub(crate) fn time_masses() {
    use group_bridge as k;
    use std::{hint::black_box,mem::size_of_val,time::Instant};
    let centre=V::new(-1.25,0.5,3.);
    let axes=[V::X,V::Y,V::Z];
    let frames=[
        Geometry{kind:Kind::Box(V::new(0.25,0.5,0.75)),centre,axes},
        Geometry{kind:Kind::Round{radius:0.375,half:1.25},centre,axes},
    ];
    let vec=|v:V|k::GMV3{x:v.x,y:v.y,z:v.z};
    let loans=frames.each_ref().map(|g|{
        let (tag,radius,half)=match g.kind {
            Kind::Box(v)=>(2,0.,v),
            Kind::Round{radius,half}=>(1,radius,V::new(0.,half,0.)),
            _=>unreachable!(),
        };
        let [x,y,z]=axes.map(vec);
        k::P3ConvexFrame{tag,radius,half:vec(half),centre:vec(centre),x,y,z}
    });
    let scales=[0.125,0.5,1.,4.];
    let rust=|i:usize|{
        let m=black_box(&frames[i&1]).volume_moment(black_box(scales[(i>>1)&3])).unwrap();
        let [xx,yy,zz,xy,xz,yz]=m.inertia;
        [m.volume,m.centre.x,m.centre.y,m.centre.z,xx,yy,zz,xy,xz,yz].map(f32::to_bits)
    };
    let laser=|i:usize|{
        let r=k::p3_geo_mass(black_box(&loans[i&1]),&[],black_box(scales[(i>>1)&3])).unwrap();
        assert!(r.present);
        let m=r.value;
        let a=m.inertia;
        [m.volume,m.centre.x,m.centre.y,m.centre.z,a.xx,a.yy,a.zz,a.xy,a.xz,a.yz].map(f32::to_bits)
    };
    for i in 0..8 {assert_eq!(rust(i),laser(i));}
    println!("sizes {} {} {} {}",size_of_val(&frames[0]),size_of_val(&loans[0]),
        size_of_val(&frames[0].volume_moment(1.)),size_of_val(&k::p3_geo_mass(&loans[0],&[],1.).unwrap()));
    const N:usize=200_000;
    fn measure(f:impl Fn(usize)->[u32;10])->(u128,u64){
        let t=Instant::now();
        let mut h=0u64;
        for i in 0..N {
            for w in black_box(f(i)){h=h.rotate_left(5).wrapping_add(u64::from(w));}
        }
        (t.elapsed().as_nanos(),black_box(h))
    }
    for round in 0..11 {
        let ((r,h),(k,b))=if round%2==0 {(measure(rust),measure(laser))}else{
            let pair=(measure(laser),measure(rust)); (pair.1,pair.0)
        };
        let (control,c)=measure(rust);
        assert_eq!((h,h),(b,c));
        println!("{N} {r} {k} {control} {h}");
    }
}
