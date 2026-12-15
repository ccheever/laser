fn inspect_class(attrs:&[Attr],class:&[Attr])->Result<Vec<Attr>,LowerError>{
    use crate::group_bridge::*;
    let mut w=Wire::default();
    let p=w.start(0,"");w.attrs(attrs);w.attrs(class);w.end(p);
    let v=bytes(77,&w);
    apply_class_plan(&v,class,at(),&|_|None)
}
