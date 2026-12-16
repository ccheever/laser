// Compile the exact adapter projection beside the untouched reference.
// Compare accepted values as well as the first failure on malformed wire.
fn compare_scene(input:&[u8], targets:&str, i:u32) -> usize {
    use exact_vector::record::try_encode;
    use exact_android_session::runtime_vector::HwuiDrawOp::*;
    let (top,bottom,dark)=(if i%4==0 {0} else {i}, i&2, i&1!=0);
    let stock=HwuiVectorScene::decode(input,top,bottom,targets,dark);
    let actual=projected::HwuiVectorScene::decode(input,top,bottom,targets,dark);
    let status=ffi::vector_validate_runtime_wire(input).unwrap() as usize;
    assert_eq!(stock.as_ref().err().copied().unwrap_or(""),ERRORS[status],"wire {i} {input:?}");
    match (stock,actual) {
        (Err(a),Err(b))=>assert_eq!(a,b,"wire {i} {input:?}"),
        (Ok(a),Ok(b))=>{
            assert_eq!(a.record,b.record,"record {i} {input:?}");
            assert_eq!(try_encode(&a.record).unwrap(),try_encode(&b.record).unwrap(),"bits {i} {input:?}");
            assert_eq!(a.ops,b.ops,"draw {i} {input:?}");
            for (x,y) in a.ops.iter().zip(&b.ops) {
                match (x,y) {
                    (Group(l),Group(r))|(Shape{width:l,..},Shape{width:r,..})=>assert_eq!(l.to_bits(),r.to_bits()),
                    _=>()
                }
            }
            assert_eq!(a.hit_targets,b.hit_targets,"targets {i} {targets:?}");
            let x=f32::from_bits(i.wrapping_mul(0x9e3779b9));
            assert_eq!(a.scrub_target(x),b.scrub_target(x),"scrub {i} {targets:?}");
        }
        _=>panic!("acceptance mismatch {i} {input:?}")
    }
    status
}

fn boundaries(chart:&[u8]) -> Vec<usize> {
    use exact_vector::record::*;
    let mut counts=vec![0;ERRORS.len()];
    let mut check=|wire:&[u8]| {
        let code=compare_scene(wire,"-0|0|1|2|a\n0|-0|1|2|b",3);
        counts[code]+=1;
    };
    for tag in 0..=255 {
        for wire in [
            &[0,tag,1,1,0,0][..], &[0,0,1,0,0,0,255,255,tag,0,0,0,0][..],
            &[0,0,1,0,0,0,255,255,1,0,tag,0,0][..],
            &[0,0,1,0,0,0,255,255,1,0,0,1,0,tag][..],
        ] { check(wire); }
    }
    check(&[4,0,0,0,0,0,1,0,255,0]);
    check(&[0;5]);
    check(&[0,0,1,0,0,0,0,0]);
    check(&[0,0,1,0,0,0,255,255,1,0,4,0,0]);
    let group=Node{parent:None,transform:None,opacity:-0.,shape:None};
    let base=decode_runtime(chart).unwrap();
    let mut variant=|r:&Record|check(&try_encode(r).unwrap());
    for n in [8,9,10,256,257] {
        let mut r=base.clone();
        r.nodes=vec![group.clone();n];
        if n<11 {
            for j in 1..n {r.nodes[j].parent=Some((j-1).try_into().unwrap());}
        }
        variant(&r);
    }
    let mut r=base.clone();
    r.nodes.push(Node{parent:Some(0),..group.clone()});
    variant(&r);
    for n in [65535,65536,65537] {
        let mut r=decode_runtime(&[0;6]).unwrap();
        r.label=Some("x".repeat(n-8));
        variant(&r);
    }
    let mut shape=|edit:&dyn Fn(&mut Shape)|{
        let mut r=base.clone();
        edit(r.nodes[0].shape.as_mut().unwrap());
        variant(&r);
    };
    for n in [2047,2048,2049] {shape(&|s|s.geometry=Geometry::Path(vec![Seg::Close;n]));}
    for v in [-100001.,-100000.,-1.,-0.,0.,1.,10.,11.,64.,65.,100000.,100001.,f32::INFINITY,f32::NAN] {
        shape(&|s|s.width=v);
        shape(&|s|s.miter=v);
        shape(&|s|s.geometry=Geometry::Ellipse{cx:v,cy:0.,rx:1.,ry:1.});
    }
    for dashes in [vec![-1.],vec![f32::MAX;2],vec![0.249],vec![0.25],vec![1.]] {
        for end in [1.,250.,251.,1000.,1001.] {
            shape(&|s|{
                s.dashes=dashes.clone();
                s.geometry=Geometry::Path(vec![Seg::Move(0.,0.),Seg::Line(end,0.)]);
            });
        }
    }
    for fill in [Paint::None,Paint::Current,Paint::Color{light:12,dark:40},Paint::Row(0)] {
        let mut r=base.clone();
        r.label=Some("β\0γ".into());
        r.rows.push(Row{site:10,what:Dynamic::Stroke});
        r.nodes.insert(0,group.clone());
        r.nodes[1].parent=Some(0);
        r.nodes[1].transform=Some([1.,0.,0.,1.,3.,4.]);
        for geometry in [Geometry::Path(vec![Seg::Cubic(1.,2.,3.,4.,5.,6.),Seg::Close]),
                         Geometry::Rect{x:0.,y:1.,w:2.,h:3.,rx:1.,ry:1.}] {
            let s=r.nodes[1].shape.as_mut().unwrap();
            s.geometry=geometry;
            s.fill=fill;
            variant(&r);
        }
    }
    for (i,n) in counts.iter().enumerate() {assert!(*n>0,"no boundary for {}",ERRORS[i]);}
    counts
}

// Compare indices, including when a caller replaced the decoded rows.
// f32 equality would hide a signed-zero choice or reject a selected NaN.
fn edited_scrubs()->[usize;2] {
    use exact_android_session::runtime_vector::HwuiHitTarget;
    let mut stock=HwuiVectorScene::decode(&[0;6],0,0,"",false).unwrap();
    let mut port=projected::HwuiVectorScene::decode(&[0;6],0,0,"",false).unwrap();
    let mut state=0x40ea_5d1du32;
    let mut sample=||{
        state^=state<<13;
        state^=state>>17;
        state^=state<<5;
        let special=[0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,
            f32::MIN_POSITIVE,-f32::MIN_POSITIVE,f32::from_bits(1),f32::from_bits(0x80000001),
            f32::MAX,-f32::MAX];
        special.get((state&31) as usize).copied().unwrap_or_else(||f32::from_bits(state))
    };
    let mut counts=[0;2];
    for i in 0..1_000_000 {
        let n=i%9;
        let mut xs=[0.0f32;8];
        for x in &mut xs[..n] {*x=sample();}
        let xs=&mut xs[..n];
        if i%2==0 {xs.sort_by(f32::total_cmp);}
        let pointer=sample();
        stock.hit_targets.clear();
        for (j,&x) in xs.iter().enumerate(){
            stock.hit_targets.push(HwuiHitTarget{x,y:0.,series_idx:0,point_idx:j.try_into().unwrap(),label:String::new()});
        }
        port.hit_targets.clone_from(&stock.hit_targets);
        let want=stock.scrub_target(pointer).map_or(u32::MAX,|r|r.point_idx);
        let borrowed=port.scrub_target(pointer).map_or(u32::MAX,|r|r.point_idx);
        let bits:Vec<_>=xs.iter().map(|x|x.to_bits()).collect();
        let packed=ffi::and_scrub(&bits,pointer).unwrap();
        assert_eq!((borrowed,packed),(want,want),"scrub {i} xs={bits:?} pointer={}",pointer.to_bits());
        let split=xs.iter().take_while(|&&x| x<pointer).count();
        counts[usize::from(xs[split..].iter().any(|&x| x<pointer))]+=1;
    }
    counts
}
