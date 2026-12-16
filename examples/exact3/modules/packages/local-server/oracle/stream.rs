// The map here is the public Rust return value. K requests each entry
// and decides how to handle the completion. Buffer sizes depend only on
// the current window. Raw byte windows can split any percent or UTF-8 unit.
fn stream_query(query: &str, width: usize, force: bool)
    -> Option<Result<std::collections::BTreeMap<String,String>,String>>
{
    use std::collections::{BTreeMap,btree_map::Entry};
    let mut map = BTreeMap::new();
    let (mut key, mut value) = (Vec::new(),Vec::new());
    let mut remaining = query.as_bytes();
    let size=width.min(remaining.len());
    let mut tmp=vec![0;size];
    let mut bytes=vec![0;3*size];
    let mut step=[0;3];
    let mut phase=u32::from(force);
    loop {
        let window=&remaining[..remaining.len().min(width)];
        let next=crate::k::ls_piece(phase,window.len()==remaining.len(),!key.is_empty(),
            window,&mut tmp,&mut bytes,&mut step).unwrap();
        if next==0 { return None; }
        let target=if step[2]==1 { &mut key } else { &mut value };
        target.extend_from_slice(&bytes[..step[1] as usize]);
        remaining=&remaining[step[0] as usize..];
        if next==3 {
            let name=String::from_utf8(std::mem::take(&mut key)).unwrap();
            let slot=map.entry(name);
            let occupied=matches!(slot,Entry::Occupied(_));
            match (crate::k::ls_piece(3,true,occupied,&[],&mut [],&mut [],&mut step).unwrap(),slot) {
                (5,Entry::Occupied(e))=>return Some(Err(e.key().clone())),
                (6,Entry::Vacant(e))=>{e.insert(String::from_utf8(std::mem::take(&mut value)).unwrap());}
                _=>unreachable!(),
            }
        }
        if next>=3 {
            if remaining.is_empty() { return Some(Ok(map)); }
            key.clear();
            value.clear();
            phase=1;
        } else {
            phase=next;
        }
    }
}
