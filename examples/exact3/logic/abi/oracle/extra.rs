use super::*;
struct Echo;
impl DataSource for Echo {
    fn query(&mut self,_:&str,_:&[Value])->Result<Value,DataError>{Ok(Value::Unit)}
}
#[test]
fn headers_and_seeded_input(){
    let mut session=Session::new(Echo);
    session.dispatch(&metadata_request()).unwrap();
    metadata_reply(session.output()).unwrap();
    session.dispatch(&activate_request()).unwrap();
    unit_reply(session.output()).unwrap();
    let mut seed=0x5eed_u32;
    for n in 0..64{
        let mut b=metadata_request();
        for _ in 0..n{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            b.push((seed>>24) as u8);
        }
        b[4]=(seed%8) as u8;
        if b[4]!=1 {let _=session.dispatch(&b);}
        let _=read_result(&mut Reader::new(&b[4..]));
        let _=read_outcome(&mut Reader::new(&b[4..]));
    }
}
#[test]
fn empty_preload(){
    let mut r=Request::get("http://x");
    r.preload=Some("".into());
    let mut w=Writer::default();
    encode_result(&mut w,Ok(Answer::Later(r)));
    assert!(read_result(&mut Reader::new(&w.into_vec())).unwrap().is_err());
}
#[test]
fn target_boundary(){
    let mut w=header(3);
    w.string("x");
    Value::list(vec![]).encode(&mut w);
    w.u8(4);
    let mut s=Session::new(Echo);
    assert_eq!(s.dispatch(&w.into_vec()).unwrap_err(),"invalid call target tag");
}
