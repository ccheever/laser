// Capture declaration order separately from the stock set and formatting.
use serde::de::{self, Deserialize, Deserializer, Visitor};
include!(concat!(env!("EA_BUILD"),"/metadata.rs"));

struct Capture<'a>(&'a mut Vec<&'static str>);
impl<'de> Deserializer<'de> for Capture<'_> {
    type Error=de::value::Error;
    fn deserialize_enum<V:Visitor<'de>>(self,_:&'static str,variants:&'static [&'static str],_:V)->Result<V::Value,Self::Error>{
        self.0.extend_from_slice(variants);
        Err(de::Error::custom("metadata only"))
    }
    fn deserialize_any<V:Visitor<'de>>(self,_:V)->Result<V::Value,Self::Error>{
        Err(de::Error::custom("missing declaration"))
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}
fn emit<T:for<'de> Deserialize<'de>>(id:&str, prefix:&str){
    let mut raw=vec![];
    assert!(T::deserialize(Capture(&mut raw)).is_err());
    let ordered=stock::names::<T>(prefix);
    let names=raw.join("\\x00")+"\\x00";
    let expected=ordered.into_iter().collect::<Vec<_>>().join("\\x00")+"\\x00";
    let bytes=expected.replace("\\x00","\0").len();
    println!(r#"pub fn test_ea_names_{id}() -> bool:
	facets no_gc, fuel
	var offsets: FixedArray[u32,{}]=fixed_new()
	var dst: FixedArray[u8,{bytes}]=fixed_new()
	let n=ea_census(prefix: b"{prefix}", names: b"{names}", edit offsets: offsets.as_mut_slice(), edit dst: dst.as_mut_slice())
	return n=={bytes} and base_compare(a: dst.as_slice(), b: b"{expected}")==0
"#,raw.len());
}
fn main(){
    emit::<exact_engine_api::Event>("event","exact_engine_api::Event");
    emit::<exact_engine_api::Reply>("reply","exact_engine_api::Reply");
    emit::<exact_scene::Observed>("observed","exact_scene::Observed");
    emit::<exact_scene::NativeEvent>("native","exact_scene::NativeEvent");
    for flags in 0..8 {
        let name=configuration(flags);
        println!(r#"pub fn test_ea_configuration_{flags}() -> bool:
	facets no_gc, fuel
	return ea_configuration(flags: {flags}, name: b"{name}")
"#);
    }
}
