// JSON sends names. A binary format may instead deliver the variant index
// as an unsigned integer, including a value too large for a u32.
use serde::de::{self, value, DeserializeSeed, EnumAccess, VariantAccess, Visitor};

struct Index(u64);

impl<'de> EnumAccess<'de> for Index {
    type Error = value::Error;
    type Variant = Self;

    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self), Self::Error> {
        let index = seed.deserialize(value::U64Deserializer::new(self.0))?;
        Ok((index, self))
    }
}

impl<'de> VariantAccess<'de> for Index {
    type Error = value::Error;

    fn unit_variant(self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, _: T) -> Result<T::Value, Self::Error> {
        unreachable!()
    }
    fn tuple_variant<V: Visitor<'de>>(self, _: usize, _: V) -> Result<V::Value, Self::Error> {
        unreachable!()
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        _: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Self::Error> {
        unreachable!()
    }
}

pub fn decode<T: de::DeserializeOwned>(index: u64) -> Result<T, value::Error> {
    T::deserialize(value::EnumAccessDeserializer::new(Index(index)))
}
