// One-time CLDR export. Record typed provider fields, never postcard output.
// Product and tuple fields remain in declaration order. Variable-length
// collections and variants carry their full 32-bit count or discriminant.
use serde::ser::{self, Serializer};
struct Fields(Vec<u8>);
type Export<T = ()> = Result<T, postcard::Error>;
fn fields<T: Serialize + ?Sized>(v: &T) -> Export<Vec<u8>> {
    let mut f = Fields(Vec::new());
    v.serialize(&mut f)?;
    Ok(f.0)
}
impl Fields {
    fn put(&mut self, tag: u8, raw: &[u8]) -> Export {
        self.0.push(tag);
        self.0.extend_from_slice(raw);
        Ok(())
    }
    fn count(&mut self, n: usize) -> Export {
        self.put(
            4,
            &u32::try_from(n)
                .map_err(|_| postcard::Error::SerializeBufferFull)?
                .to_le_bytes(),
        )
    }
}
macro_rules! scalar {
    ($fn:ident,$ty:ty,$tag:expr,$store:ty) => {
        fn $fn(self, x: $ty) -> Export {
            self.put($tag, &(x as $store).to_le_bytes())
        }
    };
}
impl<'a> Serializer for &'a mut Fields {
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
    scalar!(serialize_u8, u8, 0, u8);
    scalar!(serialize_i8, i8, 0, u8);
    scalar!(serialize_u16, u16, 1, u64);
    scalar!(serialize_u32, u32, 1, u64);
    scalar!(serialize_u64, u64, 1, u64);
    scalar!(serialize_i16, i16, 2, i64);
    scalar!(serialize_i32, i32, 2, i64);
    scalar!(serialize_i64, i64, 2, i64);
    scalar!(serialize_bool, bool, 5, u8);
    scalar!(serialize_f32, f32, 6, f32);
    scalar!(serialize_f64, f64, 7, f64);
    fn serialize_bytes(self, x: &[u8]) -> Export {
        self.put(
            3,
            &u32::try_from(x.len())
                .map_err(|_| postcard::Error::SerializeBufferFull)?
                .to_le_bytes(),
        )?;
        self.0.extend_from_slice(x);
        Ok(())
    }
    fn serialize_str(self, s: &str) -> Export {
        self.serialize_bytes(s.as_bytes())
    }
    fn serialize_char(self, c: char) -> Export {
        self.serialize_str(c.encode_utf8(&mut [0; 4]))
    }
    fn serialize_none(self) -> Export {
        self.put(8, &[0])
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Export {
        self.put(8, &[1])?;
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
        impl ser::$trait for &mut Fields {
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
