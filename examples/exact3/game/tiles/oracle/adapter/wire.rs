// The engine manages the outer framing and reader offsets. K validates
// each key before the payload is consumed, including on truncated input.
use crate::k;
use exact_game_core::data::{self, Data, DecodeError, Reader};

pub const CELL: u64 = data::fnv1a(b"Cell");
pub const FIELDS: &[data::Slot] = &[
    data::Slot {
        tag: 0,
        name: "tile",
        shape: u16::shape,
        skip: data::skip::<u16>,
        default: None,
    },
    data::Slot {
        tag: 1,
        name: "flags",
        shape: u8::shape,
        skip: data::skip::<u8>,
        default: None,
    },
];

// The engine cursor locates each field in a save with an older schema.
// Lend raw bytes to K in the same order as in a current save.
pub fn evolved_cell(r: &mut Reader) -> Result<[u8; 3], DecodeError> {
    let mut cursor = data::Cursor::default();
    cursor.plan(r, CELL, FIELDS)?;
    let [a, b] = cursor.field::<[u8; 2]>(r)?;
    let c = cursor.field::<u8>(r)?;
    cursor.finish(r);
    Ok([a, b, c])
}

pub fn rows(r: &mut Reader) -> Result<Vec<i32>, DecodeError> {
    let mut rows = Vec::new();
    for _ in 0..r.count()? {
        let at = r.position();
        let key = r.take(8)?;
        if !k::gt_admit(&rows, key).unwrap() {
            return Err(DecodeError::Invalid {
                at,
                what: "paged keys must be unique and ascending; save the map in key order",
            });
        }
        let mut row = [0; 66];
        let mut normalized = [0; 192];
        let payload = if r.saved_fields(CELL).is_some() {
            for cell in normalized.chunks_exact_mut(3) {
                cell.copy_from_slice(&evolved_cell(r)?);
            }
            &normalized[..]
        } else {
            r.take(192)?
        };
        assert!(k::gt_decode(key, payload, &mut row).unwrap());
        rows.extend_from_slice(&row);
    }
    Ok(rows)
}
