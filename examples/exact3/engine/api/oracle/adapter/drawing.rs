
ea_record!(DrawBox,1,0=>x,1=>y,2=>width,3=>height);
ea_record!(DrawList,2,0=>lists,1=>wants_frame);

const DRAW_ERRORS:&[&str]=&["UnknownSurface","Drawer","Unavailable","Full"];
impl Serialize for DrawFailure {
    fn serialize<S:serde::Serializer>(&self,ser:S)->Result<S::Ok,S::Error>{
        let (tag,payload)=match self {
            Self::UnknownSurface(s)=>(0,s.as_str()),Self::Drawer(s)=>(1,s.as_str()),
            Self::Unavailable(s)=>(2,s.as_str()),Self::Full=>(3,"")
        };
        let index=ea_k::ea_failure_shape(tag,payload.as_bytes()).unwrap();
        let name=ea_static_key(3,index,DRAW_ERRORS);
        if index==3 {ser.serialize_unit_variant("DrawFailure",index,name)}
        else {ser.serialize_newtype_variant("DrawFailure",index,name,payload)}
    }
}
impl<'de> Deserialize<'de> for DrawFailure {
    fn deserialize<D:serde::Deserializer<'de>>(de:D)->Result<Self,D::Error> {
        struct Failure;
        impl<'de> serde::de::Visitor<'de> for Failure {
            type Value=DrawFailure;
            fn expecting(&self,f:&mut std::fmt::Formatter)->std::fmt::Result {f.write_str("enum DrawFailure")}
            fn visit_enum<A:serde::de::EnumAccess<'de>>(self,data:A)->Result<DrawFailure,A::Error> {
                use serde::de::{Error,VariantAccess};
                let (name,v)=data.variant::<String>()?;
                match ea_k::ea_field_index(3,name.as_bytes()).unwrap() {
                    0=>Ok(DrawFailure::UnknownSurface(v.newtype_variant()?)),
                    1=>Ok(DrawFailure::Drawer(v.newtype_variant()?)),
                    2=>Ok(DrawFailure::Unavailable(v.newtype_variant()?)),
                    3=>{v.unit_variant()?; Ok(DrawFailure::Full)},
                    _=>Err(A::Error::unknown_variant(&name,DRAW_ERRORS))
                }
            }
        }
        de.deserialize_enum("DrawFailure",DRAW_ERRORS,Failure)
    }
}
