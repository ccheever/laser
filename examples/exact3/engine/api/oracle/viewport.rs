use super::*;

include!("view_fields.rs");

fn field_edges(errors:&[&str]){
    let mut sample=ViewportSample::default();
    sample.fold.cols=2;
    sample.fold.rows=2;
    sample.fold.segment_count=4;
    sample.regions.present=true;
    let mut cases=0;
    for i in 7..55 {
        for x in [0.,-0.,1.,-1.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,
                  f32::from_bits(0x7fc00001),f32::from_bits(0xffc00000),
                  f32::from_bits(0x7f800001),f32::from_bits(0xff800001),f32::from_bits(1),f32::MAX] {
            let mut w=ea_words(sample);
            w[i]=x.to_bits();
            let s=ea_unpack(w);
            for (part,res) in [s.validate(),s.fold.validate(),s.regions.validate()].into_iter().enumerate(){
                let code=k::ea_sample_status(&w,part as u32).unwrap();
                assert_eq!(errors[code as usize],res.err().unwrap_or(""));
            }
            let mut actual=[0;55];
            assert!(k::ea_view_project(4,&w,&mut actual).unwrap());
            assert_eq!(actual,ea_words(s));
            assert!(k::ea_view_project(3,&w,&mut actual).unwrap());
            assert_eq!(actual,ea_words(ViewportSample::from_viewport(s.viewport())));
            let mut dst=[0;4];
            for region in [0,1,2,3,4,5,255] {
                let safe=std::array::from_fn(|j|f32::from_bits(w[10+j]));
                assert!(k::ea_lookup_edges(&w,region,&mut dst).unwrap());
                assert_eq!(dst,s.regions.edges_or(region,safe).map(f32::to_bits));
            }
            for j in 0..4 {
                let (x,y)=(j%2,j/2);
                let r=s.fold.segment(x,y).unwrap();
                assert!(k::ea_lookup_segment(&w,x,y,&mut dst).unwrap());
                assert_eq!(dst,[r.x,r.y,r.width,r.height].map(f32::to_bits));
                assert_eq!(k::ea_valid_segment(dst[0],dst[1],dst[2],dst[3]).unwrap(),r.is_valid());
            }
            cases+=1;
        }
    }
    println!("{cases} viewport field combinations matched");
}

pub fn check(seed: &mut u64) {
    let errors = [
        "",
        "viewport width, height, and font must be finite and positive",
        "safe area insets must be finite and non-negative",
        "keyboard_height must be finite and non-negative",
        "layout region inset must be finite",
        "viewport fold posture must be 0 (continuous) or 1 (folded)",
        "viewport fold cols and rows must each be at least 1",
        "viewport fold grid exceeds maximum 4 segments",
        "1x1 viewport fold must carry 0 segments",
        "viewport fold segment_count must equal cols * rows",
        "viewport fold hinge coordinates must be finite and non-negative",
        "viewport fold segment rect must have finite non-negative dimensions",
    ];
    field_edges(&errors);
    let mut hit = [0; 12];
    for i in 0..20000 {
        let packed = match i % 8 {
            0 => random(seed) as u32,
            1 => 0x04020201,
            2 => 0x02010200,
            3 => 0x01010100,
            4 => 0x00ffff00,
            5 => 0x00000200,
            6 => 0x03020201,
            _ => 0x00010100,
        };
        let field = (random(seed) >> 32) as u32 % 7;
        let v = match i % 5 {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => -0.,
            _ => f32::from_bits(random(seed) as u32),
        };
        let mut s = ViewportSample::default();
        let f = &mut s.fold;
        [f.posture, f.cols, f.rows, f.segment_count] = packed.to_le_bytes();
        match field {
            0 => s.width = v,
            1 => s.safe_area.right = v,
            2 => s.keyboard_height = v,
            3 => s.regions = LayoutRegions::some([[0., 0., 0., v]; 5]),
            4 => f.hinge_w = v,
            5 => f.hinge_y = v,
            _ => {}
        }
        for (j, r) in f.segments.iter_mut().enumerate() {
            *r = SegmentRect::new((j+1) as f32, 0., 5., if j==3 {v} else {5.});
        }
        let x = ((random(seed) >> 32) % 5) as u8;
        let y = ((random(seed) >> 32) % 5) as u8;
        let segment = f.segment(x,y).map_or(0, |r| r.x.to_bits());
        let error = s.validate().err().unwrap_or("");
        let code = errors.iter().position(|&e| e==error).unwrap();
        hit[code]+=1;
        assert_eq!(k::ea_sample_probe(packed,field,v.to_bits(),x,y).unwrap(), code as u32 | segment);
    }
    assert!(hit.iter().all(|n| *n>0));
    println!("{} viewport cases matched {hit:?}",hit.iter().sum::<i32>());
}
