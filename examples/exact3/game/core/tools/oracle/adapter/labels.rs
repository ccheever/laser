pub(super) fn labels(shape:&crate::data::Shape)->Vec<u8> {
    use crate::data::Shape;
    fn name(dst:&mut Vec<u8>,text:&str){
        dst.extend_from_slice(&u32::try_from(text.len()).unwrap().to_le_bytes());
        dst.extend_from_slice(text.as_bytes());
    }
    fn visit(dst:&mut Vec<u8>,key:&str,s:&Shape){
        name(dst,key);
        match s {
            Shape::Record(r)=>for f in &r.fields {visit(dst,f.name,&f.shape);},
            Shape::Enum(e)=>for v in &e.variants {
                name(dst,v.name);
                for f in &v.fields {visit(dst,f.name,&f.shape);}
            },
            Shape::Seq(item,_)|Shape::Array(item,_)|Shape::Option(item)=>visit(dst,"",item),
            _=>{}
        }
    }
    let mut dst=Vec::new();
    visit(&mut dst,"",shape);
    dst
}
