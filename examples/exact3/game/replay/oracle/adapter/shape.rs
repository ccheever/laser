// Recover the external static diagnostic name of a node selected by K.
fn label(s:&Shape,id:u64)->Option<&'static str>{
    match s{
        Shape::Record(r) if r.id==id=>Some(r.name),
        Shape::Record(r)=>r.fields.iter().find_map(|f|label(&f.shape,id)),
        Shape::Enum(e)=>e.variants.iter().find_map(|v|{
            if variant_id(e.id,v.tag)==id {Some(v.name)}
            else {v.fields.iter().find_map(|f|label(&f.shape,id))}
        }),
        Shape::Seq(item,_)|Shape::Array(item,_)|Shape::Option(item)=>label(item,id),
        _=>None,
    }
}
fn wire(shape:&Shape)->Vec<u8>{
    let mut w=exact_game_data::Writer::new();
    shape.encode(&mut w);
    w.into_bytes()
}
let a=wire(&saved.shape);
let b=wire(shape);
let mut left=vec![0;a.len()*8];
let mut right=vec![0;b.len()*8];
let mut pairs=vec![0;a.len()*2];
let diff=grbindings::ffi::gr_shape_match(&a,&b,&mut left,&mut right,&mut pairs).unwrap();
match diff.code{
    0=>Ok(()),
    506=>Err(refusal::shape_variant_id(diff.id)),
    _=>Err(changed((diff.id,label(shape,diff.id).unwrap_or(""))))
}
