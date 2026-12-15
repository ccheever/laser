mod k {
    include!(env!("BINDINGS"));
}
use exact_diag as reference;
fn main() {
    codec();
    let mut x = 4921u32;
    let mut bytes = vec![];
    for _ in 0..1000 {
        let mut dst = [0; 71];
        assert_eq!(k::dg_revision(&bytes, &mut dst).unwrap(), 71);
        assert_eq!(reference::revision(&bytes).as_bytes(), dst);
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        bytes.push((x >> 16) as u8);
    }
    println!("1000 revisions matched");
}
fn codec(){
 let mut t=vec![99;16384]; let mut b=vec![0;65536]; let mut dst=vec![0;65536]; let mut count=0;
 let mut check=|s:&str|{
  let want=serde_json::from_str::<reference::Diagnostic>(s).map(|d|serde_json::to_vec(&d).unwrap()).unwrap_or_default();
  let n=k::dg_codec(s.as_bytes(),&mut t,&mut b,&mut dst).unwrap() as usize;
  assert_eq!(String::from_utf8_lossy(&dst[..n]),String::from_utf8_lossy(&want),"{s}");
  count+=1;
 };
 for entry in reference::catalog::ENTRIES {
   let s=entry.record;
   check(s);
   check(&s.replacen('{',"{\"unknown\":null,",1));
   check(&s.replacen('{',"{\"id\":\"x\",",1));
   check(&s.replacen("\"message\":","\"message\":123,\"m\":",1));
   check(&s.replace("\"severity\": \"error\"","\"severity\": \"other\""));
   check(&s.replace("\"id\": \"",r#""id": "\uD83D\uDE00\u0000\n\""#));
   check(&s[..s.rfind('}').unwrap()]);
 }
 println!("{count} diagnostic JSON outcomes matched");
}
