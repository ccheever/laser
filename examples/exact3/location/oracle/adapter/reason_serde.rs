// The overlay replaces Reason's serde derive with impls that call K. These
// answers are the original derive's: oracle/fuzz_model.rs compares the
// derive with K on generated identifiers. Without K the impls cannot answer.
use exact_location::Reason;
use serde::de::value::{Error, StrDeserializer, U32Deserializer};
use serde::ser::Impossible;
use serde::{Deserialize, Serialize, Serializer};

#[derive(Debug)]
struct Refused;
impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("refused")
    }
}
impl std::error::Error for Refused {}
impl serde::ser::Error for Refused {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        Refused
    }
}

// Records serialize_unit_variant; every other shape is refused.
struct Capture;
macro_rules! refuse {
    ($($name:ident($($arg:ty),*) -> $ret:ty;)*) => {
        $(fn $name(self, $(_: $arg),*) -> Result<$ret, Refused> { Err(Refused) })*
    };
}
impl Serializer for Capture {
    type Ok = (&'static str, u32, &'static str);
    type Error = Refused;
    type SerializeSeq = Impossible<Self::Ok, Refused>;
    type SerializeTuple = Impossible<Self::Ok, Refused>;
    type SerializeTupleStruct = Impossible<Self::Ok, Refused>;
    type SerializeTupleVariant = Impossible<Self::Ok, Refused>;
    type SerializeMap = Impossible<Self::Ok, Refused>;
    type SerializeStruct = Impossible<Self::Ok, Refused>;
    type SerializeStructVariant = Impossible<Self::Ok, Refused>;
    fn serialize_unit_variant(self, name: &'static str, index: u32, variant: &'static str) -> Result<Self::Ok, Refused> {
        Ok((name, index, variant))
    }
    refuse! {
        serialize_bool(bool) -> Self::Ok;
        serialize_i8(i8) -> Self::Ok;
        serialize_i16(i16) -> Self::Ok;
        serialize_i32(i32) -> Self::Ok;
        serialize_i64(i64) -> Self::Ok;
        serialize_u8(u8) -> Self::Ok;
        serialize_u16(u16) -> Self::Ok;
        serialize_u32(u32) -> Self::Ok;
        serialize_u64(u64) -> Self::Ok;
        serialize_f32(f32) -> Self::Ok;
        serialize_f64(f64) -> Self::Ok;
        serialize_char(char) -> Self::Ok;
        serialize_str(&str) -> Self::Ok;
        serialize_bytes(&[u8]) -> Self::Ok;
        serialize_none() -> Self::Ok;
        serialize_unit() -> Self::Ok;
        serialize_unit_struct(&'static str) -> Self::Ok;
        serialize_seq(Option<usize>) -> Self::SerializeSeq;
        serialize_tuple(usize) -> Self::SerializeTuple;
        serialize_tuple_struct(&'static str, usize) -> Self::SerializeTupleStruct;
        serialize_tuple_variant(&'static str, u32, &'static str, usize) -> Self::SerializeTupleVariant;
        serialize_map(Option<usize>) -> Self::SerializeMap;
        serialize_struct(&'static str, usize) -> Self::SerializeStruct;
        serialize_struct_variant(&'static str, u32, &'static str, usize) -> Self::SerializeStructVariant;
    }
    fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<Self::Ok, Refused> {
        Err(Refused)
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _: &'static str, _: &T) -> Result<Self::Ok, Refused> {
        Err(Refused)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(self, _: &'static str, _: u32, _: &'static str, _: &T) -> Result<Self::Ok, Refused> {
        Err(Refused)
    }
}

const NAMES: [&str; 11] = [
    "Table", "Syntax", "Escape", "Utf8", "UnknownRoute", "UnknownParameter", "Duplicate", "Missing", "Type", "Placement", "Limit",
];

#[test]
fn reason_serde_names_indices_and_refusals_come_from_k() {
    for (i, name) in NAMES.iter().enumerate() {
        let by_name = Reason::deserialize(StrDeserializer::<Error>::new(name)).unwrap();
        let by_index = Reason::deserialize(U32Deserializer::<Error>::new(i as u32)).unwrap();
        assert_eq!(by_name, by_index);
        assert_eq!(format!("{by_name:?}"), *name);
        assert_eq!(by_name.serialize(Capture).unwrap(), ("Reason", i as u32, *name));
    }
    let unknown = Reason::deserialize(StrDeserializer::<Error>::new("limit")).unwrap_err();
    assert_eq!(
        unknown.to_string(),
        "unknown variant `limit`, expected one of `Table`, `Syntax`, `Escape`, `Utf8`, `UnknownRoute`, \
         `UnknownParameter`, `Duplicate`, `Missing`, `Type`, `Placement`, `Limit`"
    );
    let index = Reason::deserialize(U32Deserializer::<Error>::new(11)).unwrap_err();
    assert_eq!(index.to_string(), "invalid value: integer `11`, expected variant index 0 <= i < 11");
}
