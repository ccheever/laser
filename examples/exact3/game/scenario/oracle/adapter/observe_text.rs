// Strings are borrowed domain data or the output of an earlier K call.
// No Display implementation participates in observation formatting.
trait ObservedField {
    fn bytes(&self) -> Vec<u8>;
}
fn scalar(tag:u32, raw:u64, generation:u32) -> Vec<u8> {
    let mut dst=[0;64];
    let n=scenario_k::sc_observe_value(tag,raw,generation,&mut dst).unwrap();
    dst[..n as usize].to_vec()
}
impl<T:ObservedField+?Sized> ObservedField for &T {
    fn bytes(&self)->Vec<u8> { ObservedField::bytes(*self) }
}
impl ObservedField for str {fn bytes(&self)->Vec<u8>{self.as_bytes().to_vec()}}
impl ObservedField for String {fn bytes(&self)->Vec<u8>{self.as_bytes().to_vec()}}
impl ObservedField for u64 {fn bytes(&self)->Vec<u8>{scalar(0,*self,0)}}
impl ObservedField for usize {fn bytes(&self)->Vec<u8>{scalar(0,*self as u64,0)}}
impl ObservedField for u32 {fn bytes(&self)->Vec<u8>{scalar(0,u64::from(*self),0)}}
impl ObservedField for f32 {fn bytes(&self)->Vec<u8>{scalar(1,u64::from(self.to_bits()),0)}}
impl ObservedField for bool {fn bytes(&self)->Vec<u8>{scalar(2,u64::from(*self),0)}}
impl ObservedField for exact_game_core::Entity {
    fn bytes(&self)->Vec<u8>{scalar(3,u64::from(self.index),self.generation)}
}
impl ObservedField for super::LookTarget {
    fn bytes(&self)->Vec<u8>{
        let (tag,a,b,key)=match self {
            Self::Entity(e)=>(0,e.index,e.generation,ObservedField::bytes(e)),
            Self::Instance{scope,key}=>(1,scope.0,scope.1,key.clone()),
        };
        let mut dst=vec![0;64+2*key.len()];
        let n=scenario_k::sc_target(tag,a,b,0,key.len().try_into().unwrap(),&key,&mut dst).unwrap();
        assert!(n as usize<=dst.len());
        dst.truncate(n as usize);
        dst
    }
}
macro_rules! text {
    ($code:expr $(,$field:expr)* $(,)?) => {{
        #[allow(unused_mut)]
        let mut fields=Vec::<u8>::new();
        $(
            let value=ObservedField::bytes(&($field));
            fields.extend(u32::try_from(value.len()).expect("length exceeds field width").to_le_bytes());
            fields.extend(value);
        )*
        let mut buf=vec![0;fields.len()+512];
        let n=scenario_k::sc_observe_text($code,&fields,&mut buf).unwrap();
        assert_ne!(n,u32::MAX);
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }};
}
