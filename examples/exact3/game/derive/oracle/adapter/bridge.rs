include!(concat!(env!("TMPDIR"),"/abi/derive.rs"));

// The deadline test compiles its emitted method with rustc and replaces
// "max" by "min". Its twin selects a separately compiled seeded K reducer.
pub fn latest_max(ends:&[u64], finite:&[u8])->Option<u64>{
    if std::env::var_os("GDR_OMIT_DEADLINE").is_some() { return None; }
    let r=gdr_deadline(ends,finite).unwrap();
    (r.present!=0).then_some(r.tick)
}
pub fn latest_min(ends:&[u64], finite:&[u8])->Option<u64>{
    let r=gdr_deadline_min(ends,finite).unwrap();
    (r.present!=0).then_some(r.tick)
}
pub fn select(tags:&[u32], tag:u32)->u32 { gdr_alt(tags,tag).unwrap() }
// The game workspace checks overflow in both test and release profiles.
pub const CHECKED:bool=cfg!(gdr_checked);
pub fn order<const N:usize>(flags:&[u8;N], planned:bool)->impl Iterator<Item=(u32,u32)> {
    let mut calls=[GdrCall::default();N];
    let count=if std::env::var_os("GDR_OMIT_FIELDS").is_some(){0}
        else {gdr_calls(flags,planned,&mut calls).unwrap()};
    calls.into_iter().take(count as usize).map(|c|(c.index,c.action))
}
