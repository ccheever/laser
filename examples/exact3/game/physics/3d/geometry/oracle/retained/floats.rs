// Generate each exceptional value in each component separately, including
// components that a valid authoring path would reject before computing mass.
pub(crate) fn compare_specials() {
    use group_bridge as k;
    use std::hint::black_box;
    let kv=|v:V|k::GMV3{x:v.x,y:v.y,z:v.z};
    let axes=[V::X,V::Y,V::Z];
    let [x,y,z]=axes.map(kv);
    let mut totals=[0usize;4];
    for a in [0f32,-0.,f32::from_bits(1),f32::from_bits(0x80000001),f32::INFINITY,f32::NEG_INFINITY,f32::NAN,1.,-1.] {
        for tag in [1,2] {
            for i in 0..8 {
                let mut params=[0.25,0.5,0.75,1.,-2.,3.,0.375,2.];
                params[i]=a;
                let [hx,hy,hz,cx,cy,cz,r,scale]=black_box(params);
                let centre=V::new(cx,cy,cz);
                let (half,radius,kind,shape)=if tag==2 {
                    let h=V::new(hx,hy,hz);
                    (h,0.,Kind::Box(h),Shape::Box{half:h})
                } else {
                    (V::new(0.,hy,0.),r,Kind::Round{radius:r,half:hy},Shape::Capsule{radius:r,half_height:hy})
                };
                let g=Geometry{kind,centre,axes};
                let f=k::P3ConvexFrame{tag,radius,half:kv(half),centre:kv(centre),x,y,z};
                let v=black_box(&g).volume_moment(scale).unwrap();
                let [xx,yy,zz,xy,xz,yz]=v.inertia;
                let expect=[v.volume,v.centre.x,v.centre.y,v.centre.z,xx,yy,zz,xy,xz,yz];
                let got=k::p3_geo_mass(&f,&[],scale).unwrap();
                assert!(got.present);
                let m=got.value;
                let j=m.inertia;
                let raw=[m.volume,m.centre.x,m.centre.y,m.centre.z,j.xx,j.yy,j.zz,j.xy,j.xz,j.yz];
                assert_eq!(raw.map(f32::to_bits),expect.map(f32::to_bits),"mass {tag} {i} {a}");
                totals[0]+=1;
                let c=Collider{offset:centre,..Collider::new(shape)};
                let stock=Geometry::from_shape(c,None,None,0);
                let input=k::P3GeoInput{tag,radius,half:kv(half),offset:kv(centre),..Default::default()};
                let read=k::p3_from_shape(&input).unwrap();
                let code=match stock {
                    Ok(real)=>{
                        let p=read.frame.centre;
                        assert_eq!(array(real.centre).map(f32::to_bits),[p.x,p.y,p.z].map(f32::to_bits));
                        let slop=black_box(a);
                        assert_eq!(real.sweep_slop(slop).to_bits(),k::p3_geo_limit(&f,&[],slop).unwrap().to_bits());
                        totals[2]+=1;
                        0
                    }
                    Err(StepError::Invalid("nonfinite scalar"))=>3,
                    Err(StepError::Invalid("box extents"))=>4,
                    Err(StepError::Invalid("rounded primitive"))=>5,
                    _=>unreachable!()
                };
                assert_eq!(code,read.status,"shape {tag} {i} {a}");
                totals[1]+=1;
            }
        }
    }
    for a in [0f64,-0.,f64::from_bits(1),f64::INFINITY,f64::NEG_INFINITY,f64::NAN,1.] {
        for i in 0..3 {
            let mut xyz=[1.;3];
            xyz[i]=a;
            assert_eq!(k::p3_query_finite(&xyz).unwrap(),xyz.iter().all(|x|x.is_finite()));
            totals[3]+=1;
        }
    }
    println!("{totals:?}");
}
