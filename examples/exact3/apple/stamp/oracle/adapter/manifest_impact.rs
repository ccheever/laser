fn lookup(scope: u32, key: &str) -> Option<ManifestImpact> {
    use ManifestImpact::*;
    match crate::ast::ast_impact(scope, key.as_bytes()).unwrap() {
        0 => None,
        1 => Some(StampPlist),
        2 => Some(StampEntitlements),
        3 => Some(StampPayload),
        4 => Some(NativeBinary),
        5 => Some(MetadataOnly),
        6 => Some(Scoped),
        _ => unreachable!(),
    }
}

pub fn top_level(key: &str) -> Option<ManifestImpact> {
    lookup(0, key)
}
pub fn app_key(key: &str) -> Option<ManifestImpact> {
    lookup(1, key)
}
pub fn host_platform(key: &str) -> Option<ManifestImpact> {
    lookup(2, key)
}
pub fn host_ios_key(key: &str) -> Option<ManifestImpact> {
    lookup(3, key)
}

// serde supplies tokens and owns the error object. K supplies the wire
// vocabulary, identifiers, numeric discriminants and unit-variant names.
const VALUES: [ManifestImpact; 6] = [
    ManifestImpact::StampPlist,
    ManifestImpact::StampEntitlements,
    ManifestImpact::StampPayload,
    ManifestImpact::NativeBinary,
    ManifestImpact::MetadataOnly,
    ManifestImpact::Scoped,
];
impl Serialize for ManifestImpact {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        let mut buf = [0; 20];
        let tag = crate::ast::ast_impact_index_for_encode(*self as u64).unwrap();
        let n = crate::ast::ast_impact_encode(tag, &mut buf).unwrap() as usize;
        let name = IMPACT_NAMES[tag as usize - 1];
        assert_eq!(&buf[1..n - 1], name.as_bytes());
        out.serialize_unit_variant("ManifestImpact", tag - 1, name)
    }
}
struct ImpactKey;
impl<'de> serde::de::Visitor<'de> for ImpactKey {
    type Value = ManifestImpact;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("variant identifier")
    }
    fn visit_u64<E: serde::de::Error>(self, i: u64) -> Result<Self::Value, E> {
        let tag = crate::ast::ast_impact_index_for_decode(i).unwrap();
        if tag == 0 {
            return Err(E::invalid_value(
                serde::de::Unexpected::Unsigned(i),
                &"variant index 0 <= i < 6",
            ));
        }
        Ok(VALUES[tag as usize - 1])
    }
    fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Self::Value, E> {
        self.visit_bytes(s.as_bytes())
    }
    fn visit_bytes<E: serde::de::Error>(self, s: &[u8]) -> Result<Self::Value, E> {
        let tag = crate::ast::ast_annotation(s).unwrap();
        if tag == 0 {
            return Err(E::unknown_variant(
                &String::from_utf8_lossy(s),
                &IMPACT_NAMES,
            ));
        }
        Ok(VALUES[tag as usize - 1])
    }
}
impl<'de> serde::de::DeserializeSeed<'de> for ImpactKey {
    type Value = ManifestImpact;
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_identifier(self)
    }
}
struct ImpactValue;
impl<'de> serde::de::Visitor<'de> for ImpactValue {
    type Value = ManifestImpact;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("enum ManifestImpact")
    }
    fn visit_enum<A: serde::de::EnumAccess<'de>>(self, e: A) -> Result<Self::Value, A::Error> {
        let (tag, value) = e.variant_seed(ImpactKey)?;
        serde::de::VariantAccess::unit_variant(value)?;
        Ok(tag)
    }
}
impl<'de> Deserialize<'de> for ManifestImpact {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_enum("ManifestImpact", &IMPACT_NAMES, ImpactValue)
    }
}
