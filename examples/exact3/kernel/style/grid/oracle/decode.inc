use super::*;
use laser_style as k;
pub(super) fn tracks(text: &str, canonical: bool) -> Option<GridTracks> {
    let input=GridRead::parse(text)?;
    let mut tape=Tape::default();
    for &word in &input.events {
        let index=(word>>32) as usize;
        match word as u32 {
            7=>{
                let tree=input.calculation(index,canonical)?;
                tape.calculation(&super::super::calc::grid_projection(&tree));
            }
            13=>tape.payload(13,input.text(index),0,None),
            _=>tape.events.push(word),
        }
    }
    let value=tape.publish(false);
    value.is_valid().then_some(value)
}
