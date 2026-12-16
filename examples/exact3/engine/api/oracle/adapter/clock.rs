// serde delivers format events. Feed nested input through the same reader
// so the format still enforces its own recursion limit on unknown values.
mod clock_format {
    use super::{Arrival, NonZeroU64};
    use ea_k::EaClockFields as Fields;
    use serde::{Deserialize, Serialize, de, ser::SerializeStruct};

    struct Token(Fields);
    struct Events;
    impl<'de> Deserialize<'de> for Token {
        fn deserialize<D:de::Deserializer<'de>>(d:D) -> Result<Self,D::Error> {
            d.deserialize_any(Events)
        }
    }
    impl<'de> de::Visitor<'de> for Events {
        type Value=Token;
        fn expecting(&self,f:&mut core::fmt::Formatter)->core::fmt::Result {
            f.write_str("untagged enum ArrivalRecord")
        }
        fn visit_unit<E:de::Error>(self)->Result<Token,E>{Ok(Token(Fields::default()))}
        fn visit_none<E:de::Error>(self)->Result<Token,E>{self.visit_unit()}
        fn visit_bool<E:de::Error>(self,_:bool)->Result<Token,E>{self.visit_unit()}
        fn visit_str<E:de::Error>(self,_:&str)->Result<Token,E>{self.visit_unit()}
        fn visit_bytes<E:de::Error>(self,_:&[u8])->Result<Token,E>{self.visit_unit()}
        fn visit_f64<E:de::Error>(self,v:f64)->Result<Token,E>{
            Ok(Token(Fields{mask:4,ingress:v.to_bits(),observed:0}))
        }
        fn visit_i64<E:de::Error>(self,v:i64)->Result<Token,E>{self.visit_f64(v as f64)}
        fn visit_u64<E:de::Error>(self,v:u64)->Result<Token,E>{self.visit_f64(v as f64)}
        fn visit_seq<A:de::SeqAccess<'de>>(self,mut seq:A)->Result<Token,A::Error>{
            while seq.next_element::<Token>()?.is_some() {}
            self.visit_unit()
        }
        fn visit_map<M:de::MapAccess<'de>>(self,mut map:M)->Result<Token,M::Error>{
            let mut state=Fields::default();
            while let Some(name)=map.next_key::<String>()? {
                let field=ea_k::ea_field_index(4,name.as_bytes()).unwrap();
                let Token(v)=map.next_value()?;
                state=ea_k::ea_clock_field(&state,field,&v).unwrap();
            }
            Ok(Token(state))
        }
    }
    impl<'de> Deserialize<'de> for Arrival {
        fn deserialize<D:de::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
            let Token(input)=Token::deserialize(d)?;
            let r=ea_k::ea_clock_finish(&input).unwrap();
            match r.mask {
                0=>Err(de::Error::custom("data did not match any variant of untagged enum ArrivalRecord")),
                1=>Err(de::Error::custom("supply a finite reading on the session clock")),
                _=>Ok(Arrival{ingress_bits:NonZeroU64::new(r.ingress).unwrap(),observed_ms:f64::from_bits(r.observed)})
            }
        }
    }
    impl Serialize for Arrival {
        fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{
            let r=ea_k::ea_clock_emit(self.ingress_bits.get(),self.observed_ms.to_bits()).unwrap();
            let ms=f64::from_bits(r.ingress);
            match r.mask {
                4=>s.serialize_f64(ms),
                3=>{
                    let mut m=s.serialize_struct("ArrivalRecord",2)?;
                    m.serialize_field("ingress_ms",&ms)?;
                    m.serialize_field("observed_ms",&f64::from_bits(r.observed))?;
                    m.end()
                }
                _=>unreachable!()
            }
        }
    }
}
