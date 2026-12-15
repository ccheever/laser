
pub(crate) fn aw_changed(old: &[WorldAnchor], next: &[WorldAnchor]) -> bool {
    use crate::k::*;
    fn loan(a: WorldAnchor) -> GhWorldAnchor {
        GhWorldAnchor { id:a.id, screen_x:a.screen_x, screen_y:a.screen_y,
            depth:a.depth, visible:a.visible }
    }
    let mut i=0;
    let mut same=true;
    loop {
        match aw_anchor_action(old.len() as u32,next.len() as u32,i as u32,same).unwrap() {
            0 => return false,
            1 => return true,
            2 => {
                same=aw_anchor_equal(&loan(old[i]),&loan(next[i])).unwrap();
                i+=1;
            }
            _ => unreachable!(),
        }
    }
}

fn aw_refusal(code: u32, size: u64) -> Refusal {
    let mut buf=[0;64];
    let n=crate::k::aw_render_error(code,size,&mut buf).unwrap();
    Refusal(String::from_utf8(buf[..n as usize].to_vec()).unwrap())
}
