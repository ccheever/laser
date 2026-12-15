// Copy K's declaration into the provider's static Slot and About carriers.
// Cursor remains the game-data provider for saves with an evolution plan.
use crate::{bridge, Override};
use exact_game_core::data::{self as d, Data, DecodeError, Reader};
use g3_native as k;
include!("declaration.rs");

fn read(r: &mut Reader, skip: bool, fields: &mut [u32]) -> Result<(), DecodeError> {
    let bytes = r.rest();
    let end = r.position() + bytes.len();
    // One Override fits in sixty bytes even when every field is present.
    let result = k::g3_override_read(&bytes[..bytes.len().min(60)], skip, fields).unwrap();
    r.take(result.completed as usize)?;
    match (result.status, result.detail) {
        (0, 0) => Ok(()),
        (1, 1) => Err(DecodeError::End { at: end }),
        (1, 2) => Err(DecodeError::Invalid {
            at: r.position() - 1,
            what: "a bool",
        }),
        status => panic!("invalid ABI reply {status:?}"),
    }
}

impl Data for Override {
    fn encode(&self, w: &mut d::Writer) {
        let mut bytes = [0; 60];
        let len = k::g3_override_encode(&bridge::over(*self), &mut bytes).unwrap();
        assert!(len > 0);
        w.raw(&bytes[..len as usize]);
    }

    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        let id = k::g3_override_id().unwrap();
        if r.saved_fields(id).is_some() {
            return saved(r, id);
        }
        let mut w = [0; 14];
        read(r, false, &mut w)?;
        Ok(bridge::from_over(k::G3Override {
            mask: w[0],
            base_r: w[1],
            base_g: w[2],
            base_b: w[3],
            base_a: w[4],
            metallic: w[5],
            roughness: w[6],
            clearcoat: w[7],
            translucency: w[8],
            pattern_scale: w[9],
            pattern_strength: w[10],
            emissive_r: w[11],
            emissive_g: w[12],
            emissive_b: w[13],
        }))
    }

    fn skip(r: &mut Reader) -> Result<(), DecodeError> {
        let id = k::g3_override_id().unwrap();
        if r.saved_fields(id).is_some() {
            return d::step(r, id, SLOTS);
        }
        read(r, true, &mut [])
    }
    fn shape() -> d::Shape {
        d::Shape::Record(d::Record {
            id: k::g3_override_id().unwrap(),
            name: d::shown(<Self as d::Named>::NAME),
            fields: d::fields(SLOTS),
            retired: d::Retired(vec![]),
        })
    }
    fn about() -> d::About {
        assert_eq!(k::g3_override_id().unwrap(), DECLARED_ID);
        ABOUT
    }
}
