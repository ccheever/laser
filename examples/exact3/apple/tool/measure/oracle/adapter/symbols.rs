// The measure fixtures consume the symbols group's existing K entry points.
use crate::measure_ffi as k;
// -- pub fn live_symbols(
let mut raw=vec![0;map.len()];
let mut n=k::at_ledger_live_symbols(map,&mut raw).unwrap();
if n<0 {
    raw.resize(u32::try_from(-n).unwrap() as usize,0);
    n=k::at_ledger_live_symbols(map,&mut raw).unwrap();
}
raw.truncate(usize::try_from(n).unwrap());
if raw[0]!=0 {return Err(String::from_utf8(raw[1..].into()).unwrap().into())}
Ok(raw[1..].chunks_exact(8).map(|pair|{
    let start=u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize;
    let size=u32::from_le_bytes(pair[4..].try_into().unwrap()) as usize;
    &map[start..start+size]
}).collect())
// -- pub fn rust_crate(
let span=k::at_ledger_rust_crate(name.as_bytes()).unwrap();
let start=(span>>32) as usize;
(span!=0).then(|| &name[start..start+span as u32 as usize])
