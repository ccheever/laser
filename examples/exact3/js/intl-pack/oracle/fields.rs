// Forward ICU's Serialize callbacks without producing encoded bytes here.
// Only the field kinds in the pinned data are supported by the K visitor.
use serde::ser::{self, Serializer};
struct Fields<'a>(&'a mut Session);
type Export<T = ()> = Result<T, postcard::Error>;
impl Fields<'_> {
    fn send(&mut self, kind: u32, word: u64, raw: &[u8]) -> Export {
        if self.0.field(0, kind, word, raw).unwrap() {
            Ok(())
        } else {
            Err(postcard::Error::SerializeBufferFull)
        }
    }
    fn count(&mut self, n: usize) -> Export {
        self.send(4, n as u64, &[])
    }
}
macro_rules! scalar {
    ($method:ident,$ty:ty,$kind:expr) => {
        fn $method(self, x: $ty) -> Export {
            self.send($kind, x as u64, &[])
        }
    };
}
impl Serializer for &mut Fields<'_> {
    type Ok = ();
    type Error = postcard::Error;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;
    fn is_human_readable(&self) -> bool {
        false
    }
    scalar!(serialize_u8, u8, 0);
    scalar!(serialize_u16, u16, 1);
    scalar!(serialize_u32, u32, 1);
    scalar!(serialize_u64, u64, 1);
    scalar!(serialize_i8, i8, 2);
    scalar!(serialize_i16, i16, 2);
    scalar!(serialize_i32, i32, 2);
    scalar!(serialize_i64, i64, 2);
    scalar!(serialize_bool, bool, 5);
    fn serialize_f32(self, x: f32) -> Export {
        self.send(6, x.to_bits().into(), &[])
    }
    fn serialize_f64(self, x: f64) -> Export {
        self.send(7, x.to_bits(), &[])
    }
    fn serialize_bytes(self, x: &[u8]) -> Export {
        self.send(3, 0, x)
    }
    fn serialize_str(self, s: &str) -> Export {
        self.serialize_bytes(s.as_bytes())
    }
    fn serialize_char(self, c: char) -> Export {
        self.serialize_str(c.encode_utf8(&mut [0; 4]))
    }
    fn serialize_none(self) -> Export {
        self.send(8, 0, &[])
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Export {
        self.send(8, 1, &[])?;
        v.serialize(self)
    }
    fn serialize_unit(self) -> Export {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Export {
        Ok(())
    }
    fn serialize_unit_variant(self, _: &'static str, id: u32, _: &'static str) -> Export {
        self.count(id as usize)
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, v: &T) -> Export {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        id: u32,
        _: &'static str,
        v: &T,
    ) -> Export {
        self.count(id as usize)?;
        v.serialize(self)
    }
    fn serialize_seq(self, n: Option<usize>) -> Export<Self> {
        self.count(n.ok_or(postcard::Error::SerializeBufferFull)?)?;
        Ok(self)
    }
    fn serialize_map(self, n: Option<usize>) -> Export<Self> {
        self.serialize_seq(n)
    }
    fn serialize_tuple(self, _: usize) -> Export<Self> {
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Export<Self> {
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        id: u32,
        _: &'static str,
        _: usize,
    ) -> Export<Self> {
        self.count(id as usize)?;
        Ok(self)
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Export<Self> {
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        id: u32,
        _: &'static str,
        _: usize,
    ) -> Export<Self> {
        self.count(id as usize)?;
        Ok(self)
    }
}
macro_rules! group {
    ($trait:ident, $($method:ident $(($name:ident))?),+) => {
        impl ser::$trait for &mut Fields<'_> {
            type Ok=();
            type Error=postcard::Error;
            $(fn $method<T: Serialize+?Sized>(&mut self,$($name:&'static str,)? v:&T)->Export {v.serialize(&mut **self)})+
            fn end(self)->Export {Ok(())}
        }
    }
}
group!(SerializeTuple, serialize_element);
group!(SerializeTupleStruct, serialize_field);
group!(SerializeTupleVariant, serialize_field);
group!(SerializeSeq, serialize_element);
group!(SerializeMap, serialize_key, serialize_value);
group!(SerializeStruct, serialize_field(_name));
group!(SerializeStructVariant, serialize_field(_name));
