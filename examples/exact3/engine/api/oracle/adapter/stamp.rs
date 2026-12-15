// Non-JSON serializers supply their own primitive representation. Keep
// the newtype boundary, validating the admitted number through K.
impl serde::Serialize for ReplyStamp {
    fn serialize<S:serde::Serializer>(&self, serializer:S)->Result<S::Ok,S::Error>{
        let v=self.0.get();
        assert!(ea_k::ea_stamp_valid(v).unwrap());
        serializer.serialize_newtype_struct("ReplyStamp",&v)
    }
}
impl<'de> serde::Deserialize<'de> for ReplyStamp {
    fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
        struct Stamp;
        impl<'de> serde::de::Visitor<'de> for Stamp {
            type Value=ReplyStamp;
            fn expecting(&self,f:&mut core::fmt::Formatter<'_>)->core::fmt::Result{
                f.write_str("tuple struct ReplyStamp")
            }
            fn visit_newtype_struct<E:serde::Deserializer<'de>>(self,d:E)->Result<Self::Value,E::Error>{
                let value=<u64 as serde::Deserialize>::deserialize(d)?;
                if !ea_k::ea_stamp_valid(value).unwrap(){
                    return Err(serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(value),&"a nonzero u64"))
                }
                Ok(ReplyStamp(NonZeroU64::new(value).unwrap()))
            }
        }
        d.deserialize_newtype_struct("ReplyStamp",Stamp)
    }
}
