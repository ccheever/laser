fn hex(data:&[u8])->String {
    data.iter().map(|b|format!("{b:02x}")).collect()
}
fn compare(a:&[u8],b:&[u8],deep:bool) {
    let result=if deep {first_difference(a,b)} else {first_difference_shallow(a,b)};
    let mut tag=0;
    let mut status=0;
    let mut path=String::new();
    let (mut x,mut y)=(String::new(),String::new());
    match result {
        Err(LoadError::NotASave)=>status=1,
        Err(LoadError::Version{..})=>status=2,
        Err(LoadError::Decode(data::DecodeError::End{..}))=>status=3,
        Err(LoadError::Decode(data::DecodeError::Invalid{..}))=>status=4,
        Err(LoadError::Chance{..})=>status=5,
        Err(e)=>panic!("{e:?}"),
        Ok(None)=>{},
        Ok(Some(d))=>{
            use Section::*;
            tag=match d.section {
                Identity=>1,Schema=>2,Clock=>3,Arguments=>4,ContentArguments=>5,Allocator=>6,
                Component(_)=>7,Resource(_)=>8,Input=>9,Messages=>10,Cues=>11,Emitted=>12,Capability(_)=>13,
            };
            path=d.field.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
            (x,y)=(d.a,d.b);
        }
    }
    println!("save\t{}\t{}\t{deep}\t{status}\t{tag}\t{path}\t{x}\t{y}",hex(a),hex(b));
}
fn mode<const MODE:u8>() {
    let (mut a,mut b)=(start::<MODE>(1),start::<MODE>(2));
    compare(&a.save(),&b.save(),true);
    if MODE==0 {return;}
    compare(&a.save(),&b.save(),false);
    let (c,d)=(a.checkpoint().open(),b.checkpoint().open());
    compare(&c.save(),&d.save(),true);
    let budget=ForkBudget{ticks:1,bytes:0};
    compare(&a.fork(budget).unwrap().save(),&b.fork(budget).unwrap().save(),true);
    let load=|s:&Sim|{
        let source=Content::default();
        source.add(encode(&ContentValue(7)));
        Sim::load_with::<Scene<MODE>>(&s.save(),&source).unwrap()
    };
    let (loaded_a,loaded_b)=(load(&a),load(&b));
    compare(&loaded_a.save(),&loaded_b.save(),true);
    compare(&a.save(),&loaded_a.save(),true);
    compare(&b.save(),&loaded_b.save(),true);
    a.set_args(Args{start:3});
    b.set_args(Args{start:4});
    a.step(1);
    b.step(1);
    compare(&a.save(),&b.save(),true);
}
pub fn harvest() {
    let simple=minimal(&[3],b"",b"");
    let nested=minimal(&[14,3],b"",b"");
    let first=minimal(&[3],b"a",b"a");
    let other=minimal(&[3],b"b",b"a");
    let last=minimal(&[3],b"a",b"b");
    for (x,y) in [(&simple,&nested),(&nested,&simple),(&simple,&first),(&other,&first),(&first,&last)] { compare(x,y,true); }
    mode::<0>(); mode::<1>(); mode::<2>();
    let a=start::<0>(10).save();
    for cut in [0,7,8,11,12,24,29,39,40,a.len()-1] {
        compare(&a,&a[..cut],true);
    }
    for p in [0,8,13,22,28,33] {
        let mut b=a.clone();
        b[p]^=128;
        compare(&b,&a,true);
    }
    let mut b=start::<0>(10);
    b.step(1);
    compare(&a,&b.save(),true);
}

fn minimal(shape:&[u8],name:&[u8],body:&[u8])->Vec<u8>{
    let mut bytes=start::<0>(10).save()[..40].to_vec();
    bytes.extend(shape);
    bytes.extend([0;52]);
    bytes.extend(u32::from(!name.is_empty()).to_le_bytes());
    if !name.is_empty(){
        for span in [name,body] {
            bytes.extend((span.len() as u32).to_le_bytes());
            bytes.extend(span);
        }
    }
    bytes
}
