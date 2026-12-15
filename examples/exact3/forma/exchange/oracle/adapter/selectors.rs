use crate::{k,View};
/// Name a reporting target.
pub fn block_name(t:&Target)->String{
    crate::text(|dst|k::forma_import_block(t.0.as_deref().unwrap_or_default().as_bytes(),t.0.is_some(),t.1,dst).unwrap())
}
/// Return the variable as a borrowed span.
pub fn reference(value:&str)->Option<&str>{
    let r=k::forma_import_reference(value.as_bytes()).unwrap();
    (r!=0).then(||&value[r as u32 as usize..(r>>32) as usize])
}
/// Borrow the simple selectors.
pub fn split_compound(w:&str)->Vec<&str>{
    let b=crate::loan(|dst|k::forma_import_compound(w.as_bytes(),dst).unwrap());
    let mut v=View(&b);let mut start=0;
    let mut out=vec![];
    while !v.0.is_empty(){let end=v.word() as usize;out.push(&w[start..end]);start=end}
    out
}
/// Compose and deduplicate one level at a time.
pub fn nested(rules:&[&String])->Vec<String>{
    let mut parents=vec![0;4];
    let mut table=vec![0;99];let mut alts=vec![0;32];
    let mut spans=vec![0;48];let mut order=vec![0;16];let mut tmp=vec![0;256];
    for s in rules{
        let b=crate::loan(|dst|{
            let n=k::forma_import_nested(s.as_bytes(),&parents,&mut table,&mut alts,&mut spans,&mut order,&mut tmp,dst).unwrap();
            if n==u32::MAX{
                table.resize(2*table.len(),0);alts.resize(2*alts.len(),0);
                spans.resize(2*spans.len(),0);order.resize(2*order.len(),0);
                tmp.resize(2*tmp.len(),0)
            }
            n
        });
        if b.is_empty(){return vec![]}
        parents=b;
    }
    let mut v=View(&parents);
    let mut out=Vec::new();
    while !v.0.is_empty(){out.push(v.text())}
    out
}
