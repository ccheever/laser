// The engine manages the outer framing and reader offsets. K validates
// each key before the payload is consumed, including on truncated input.
use crate::k;
use exact_game_core::data::{DecodeError, Reader};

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
        assert!(k::gt_decode(key, r.take(192)?, &mut row).unwrap());
        rows.extend_from_slice(&row);
    }
    Ok(rows)
}
