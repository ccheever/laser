use super::wc::{save,Tree};
pub(super) fn split_light_dark(raw:&str)->Option<(&str,&str)>{
    let result=original_split_light_dark(raw);
    let mut bytes=vec![];
    if let Some((a,b))=result{
        for s in [a,b] {
            let start=u32::try_from(s.as_ptr() as usize-raw.as_ptr() as usize).unwrap();
            bytes.extend(start.to_le_bytes());
            bytes.extend(start.checked_add(u32::try_from(s.len()).unwrap()).unwrap().to_le_bytes());
        }
    }
    save(12,raw.as_bytes(),&bytes);
    result
}
pub(super) fn same_light_dark(raw:&str)->bool{
    let result=original_same_light_dark(raw);
    save(13,raw.as_bytes(),&[result as u8]);
    result
}
pub(super) fn dark_accent_fill(e:&Expr)->bool{
    let result=original_dark_accent_fill(e);
    let mut t=Tree::new();
    t.expr(e);
    t.end();
    t.classify();
    save(14,&t.data,&[result as u8]);
    result
}
