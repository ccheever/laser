/// Compute the operations in source order.
pub fn reconcile(design:&Design,axes:&[(String,Vec<String>)],owned:&[&str],tokens:&[Mapped])->Vec<Op>{
    let s=crate::xwire::packet(design,&crate::Vocab::default(),tokens,axes,owned,&[]);
    let mut tab=vec![0;6*design.tokens.len()+3];
    let mut tmp=vec![0;s.len()];
    let b=crate::loan(|dst|k::forma_import_reconcile(&s,&mut tab,&mut tmp,dst).unwrap());
    let mut v=View(&b);
    let mut result=vec![];
    while !v.0.is_empty(){
        v.word();
        result.push(operation(v.word(),&mut v));
    }
    result
}
