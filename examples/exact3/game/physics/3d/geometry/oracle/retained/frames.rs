// Compiled as a child of the original query_shapes module in scratch.
use super::*;
use group_bridge as k;
fn kv(v:V)->k::GMV3{k::GMV3{x:v.x,y:v.y,z:v.z}}
fn words(p:k::PcPoint)->[u64;3]{[p.x,p.y,p.z].map(f64::to_bits)}
pub(crate) fn compare(count:usize){
    let specials=[0.0f32,-0.,f32::from_bits(1),f32::from_bits(0x80000001),f32::INFINITY,f32::NEG_INFINITY,f32::NAN];
    let points=[0.0f64,-0.,f64::from_bits(1),f64::from_bits(0x8000000000000001),f64::INFINITY,f64::NEG_INFINITY,f64::NAN];
    let mut state=0xbec9b1e6u32;
    let mut next=||{
        state^=state<<13;
        state^=state>>17;
        state^=state<<5;
        (state as i32) as f32/2147483648.
    };
    let mut nan_bits=0u64;
    // Compare every word. Keep a separate count for the R4 exception
    // because K f64_to_bits returns one canonical quiet NaN.
    let mut check=|a:[u64;3],b:&[u64],name:&str,i:usize|{
        assert_eq!(b.len(),3);
        for (x,&y) in a.into_iter().zip(b){
            if x==y {continue;}
            assert!(f64::from_bits(x).is_nan() && f64::from_bits(y).is_nan(),"{name} case {i} {x:x} {y:x}");
            nan_bits+=1;
        }
    };
    let mut packets=0;
    let mut errors=0;
    let mut buf=vec![0u64;256];
    for i in 0..count{
        // Translation, quaternion, scale, centre, three axes, half-widths
        // and radius. Probe one component at a time across the whole set.
        let mut inputs:[f32;26]=std::array::from_fn(|_|next());
        let mut p:[f64;3]=std::array::from_fn(|_|f64::from(next()));
        let field=(i/7)%30;
        if field<26 {inputs[field]=specials[i%7];}
        else if field<29 {p[field-26]=points[i%7];}
        let v=|j:usize|V::new(inputs[j],inputs[j+1],inputs[j+2]);
        let [x,y,z,w]=[inputs[3],inputs[4],inputs[5],inputs[6]];
        let at=Pose{translation:v(0),rotation:Quat{x,y,z,w},scale:v(7)};
        let pose=k::GMPose{t:kv(at.translation),q:k::GMQuat{x,y,z,w},s:kv(at.scale)};
        let centre=v(10);
        let axes=[v(13),v(16),v(19)];
        let (tag,half,radius,kind)=if (i/210)%2==0{
            (2,v(22),0.,Kind::Box(v(22)))
        }else{
            let half=inputs[23];
            let radius=inputs[25];
            (1,V::new(0.,half,0.),radius,Kind::Round{radius,half})
        };
        let g=Geometry{kind,centre,axes};
        let [x,y,z]=axes.map(kv);
        let f=k::P3ConvexFrame{tag,half:kv(half),radius,centre:kv(centre),x,y,z};
        let basis=Frame::new(&g,at);
        let native=k::p3_query_frame(&f,&pose).unwrap();
        check(words(native.origin),&basis.origin.0.map(f64::to_bits),"origin",i);
        for (a,b) in [native.x,native.y,native.z].into_iter().zip(basis.axes){
            check(words(a),&b.0.map(f64::to_bits),"axis",i);
        }
        let point=k::PcPoint{x:p[0],y:p[1],z:p[2]};
        check(words(k::p3_query_place(&native,&point).unwrap()),&basis.place(Point(p)).0.map(f64::to_bits),"place",i);
        check(words(k::p3_geo_query_extent(&native,&point).unwrap()),&basis.reach(Point(p)).0.map(f64::to_bits),"reach",i);
        let original=g.query_core(at);
        let finite=original.vertices.iter().all(|p|p.0.iter().all(|c|c.is_finite()));
        let cast=(i/420)%2==0;
        let got=k::p3_geo_packet(&f,&[],&pose,&Default::default(),0,cast,&mut buf).unwrap();
        if cast && !finite {
            assert_eq!((got.status,got.next,got.used),(1,0,0));
            errors+=1;
            continue;
        }
        assert_eq!((got.status,got.next),(0,1));
        assert_eq!(buf[0],original.radius.to_bits(),"radius {i}");
        assert_eq!(buf[2] as usize,original.vertices.len());
        let n=5+3*original.vertices.len();
        assert!(n<=got.used as usize);
        for (a,b) in original.vertices.iter().zip(buf[5..n].chunks_exact(3)){
            check(a.0.map(f64::to_bits),b,"vertex",i);
        }
        packets+=1;
    }
    println!("[{count},{packets},{errors},{nan_bits}]");
}
