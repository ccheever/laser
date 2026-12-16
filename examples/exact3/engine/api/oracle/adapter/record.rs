
// serde requires static field names. Resolve the name requested by K against
// this type's static Rust keys. The serializer consumes one primitive per call.
fn ea_static_key(schema:u32, i:u32, names:&'static [&'static str]) -> &'static str {
    let mut name=[0u8;16];
    let n=ea_k::ea_field_name(schema,i,&mut name).unwrap() as usize;
    names.iter().copied().find(|key|key.as_bytes()==&name[..n])
        .expect("K returned a field without static storage")
}

macro_rules! ea_record {
    ($ty:ident, $schema:expr, $($index:literal => $field:ident),+) => {
        impl Serialize for $ty {
            fn serialize<S:serde::Serializer>(&self,ser:S)->Result<S::Ok,S::Error> {
                use serde::ser::SerializeStruct;
                let count=ea_k::ea_field_count($schema).unwrap();
                let mut map=ser.serialize_struct(stringify!($ty),count as usize)?;
                for i in 0..count {
                    let name=ea_static_key($schema,i,&[$(stringify!($field)),+]);
                    match i {
                        $($index=>map.serialize_field(name,&self.$field)?,)+
                        _=>unreachable!()
                    }
                }
                map.end()
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D:serde::Deserializer<'de>>(de:D)->Result<Self,D::Error> {
                struct Record;
                impl<'de> serde::de::Visitor<'de> for Record {
                    type Value=$ty;
                    fn expecting(&self,f:&mut std::fmt::Formatter)->std::fmt::Result {
                        f.write_str(concat!("struct ",stringify!($ty)))
                    }
                    fn visit_map<M:serde::de::MapAccess<'de>>(self,mut map:M)->Result<$ty,M::Error> {
                        use serde::de::Error;
                        let mut seen=0;
                        $(let mut $field=None;)+
                        while let Some(key)=map.next_key::<String>()? {
                            let i=ea_k::ea_field_index($schema,key.as_bytes()).unwrap();
                            seen=ea_k::ea_seen_field($schema,seen,i).unwrap();
                            match i {
                                $($index=>{
                                    if seen==256 {return Err(M::Error::duplicate_field(stringify!($field)))}
                                    $field=Some(map.next_value()?);
                                },)+
                                _=>{map.next_value::<serde::de::IgnoredAny>()?;}
                            }
                        }
                        if !ea_k::ea_fields_complete($schema,seen).unwrap(){
                            let i=ea_k::ea_missing_field($schema,seen).unwrap();
                            let key=ea_static_key($schema,i,&[$(stringify!($field)),+]);
                            return Err(M::Error::missing_field(key))
                        }
                        Ok($ty{$($field:$field.unwrap()),+})
                    }
                    fn visit_seq<A:serde::de::SeqAccess<'de>>(self,mut seq:A)->Result<$ty,A::Error> {
                        use serde::de::Error;
                        let mut seen=0;
                        $(let $field=seq.next_element()?.ok_or_else(||A::Error::invalid_length($index,&self))?;
                          seen=ea_k::ea_seen_field($schema,seen,$index).unwrap();)+
                        if !ea_k::ea_fields_complete($schema,seen).unwrap() {return Err(A::Error::custom("invalid sequence"))}
                        Ok($ty{$($field),+})
                    }
                }
                de.deserialize_struct(stringify!($ty),&[$(stringify!($field)),+],Record)
            }
        }
    }
}
