// Bridge the five public unit enums to game-data's Rust trait and schema.
// K validates and writes the wire tag. The caller owns the stream cursor.
macro_rules! input_data {
    ($ty:ident, $group:literal, $($variant:ident),+) => {
        const _: () = {
            use exact_game_core::data as d;
            const NAME: &str = stringify!($ty);
            const ID: u64 = d::fnv1a(NAME.as_bytes());
            const UNIT: d::Fields = d::Fields {
                form: d::Form::Unit, fields: &[], marked: &d::DESCRIBED,
            };
            impl d::Named for $ty { const NAME: &'static str = NAME; }
            impl d::SavedField for $ty { const INLINE: bool = true; }
            impl d::Printed for $ty {
                const PRINTS: &'static [(u32, u64)] = &[$((
                    Self::$variant as u32, d::variant_fingerprint(NAME, stringify!($variant))
                )),+];
            }
            impl d::Data for $ty {
                fn encode(&self, w: &mut d::Writer) {
                    let mut bytes = [0; 4];
                    let n = k::gi_write_tag($group, *self as u32, &mut bytes).unwrap();
                    w.raw(&bytes[..n as usize]);
                }
                fn decode(r: &mut d::Reader) -> Result<Self, d::DecodeError> {
                    let result = k::gi_read_tag($group, &r.rest()[..r.rest().len().min(4)]).unwrap();
                    let tag = result as u32;
                    if result >> 32 == 2 {
                        return Err(d::DecodeError::End { at: r.position() + tag as usize });
                    }
                    r.take(4)?;
                    if result >> 32 != 0 {
                        return Err(d::DecodeError::UnknownVariant { ty: ID, tag });
                    }
                    Ok(Self::ALL[tag as usize])
                }
                fn skip(r: &mut d::Reader) -> Result<(), d::DecodeError> {
                    let tag = Self::decode(r)? as u32;
                    d::step(r, d::variant_id(ID, tag), &[])
                }
                fn shape() -> d::Shape {
                    d::Shape::Enum(d::Enum {
                        id: ID, name: d::shown(NAME),
                        variants: d::variants(&[$(d::Alt {
                            id: d::variant_id(ID, Self::$variant as u32),
                            tag: Self::$variant as u32, name: d::shown(stringify!($variant)),
                            slots: &[], retired: &[], planned: false,
                        }),+]),
                    })
                }
                fn about() -> d::About {
                    d::About::Enum(NAME, &[UNIT; Self::ALL.len()])
                }
            }
        };
    };
}
