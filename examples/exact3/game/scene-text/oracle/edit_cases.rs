use crate::edits::{Refusal, Unwritable::*};
pub fn record() {
    for (i, why) in [Path, Value, Missing, LeftOut, Grows, Variant, Step, Refused]
        .into_iter()
        .enumerate()
    {
        for path in ["", "X/row", "灯/🌧/a\0"] {
            let r = Refusal {
                path: path.into(),
                why,
                refusals: vec![],
            };
            let mut data = vec![i as u8];
            for s in [path, r.code(), &r.to_string()] {
                data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                data.extend(s.as_bytes());
            }
            for x in data {
                print!("{x:02x}")
            }
            println!();
        }
    }
}
