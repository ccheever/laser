use crate::producer::Solids;
use exact_game_render_core::{Blend, PipelineId, Registrar};
use g3_native as k;
use std::sync::OnceLock;
type Declare<M> = fn(&Solids<M>, &mut Registrar<'_>, &mut Vec<PipelineId>, &mut [[usize; 3]; 2]);
pub(crate) struct Panes<M: crate::producer::models::Mode> {
    #[cfg(not(exact_baked_shaders))]
    pub text: fn(&mut String, bool),
    pub declare: Declare<M>,
}
#[cfg(not(exact_baked_shaders))]
fn text(out: &mut String, shadowed: bool) {
    let src = include_bytes!("pane.wgsl");
    let size = k::g3_panes_text(src, shadowed, &mut []).unwrap();
    let mut bytes = vec![0; size as usize];
    assert_eq!(k::g3_panes_text(src, shadowed, &mut bytes).unwrap(), size);
    out.push_str(std::str::from_utf8(&bytes).unwrap());
}
fn name(sun: u32) -> &'static str {
    static NAMES: [OnceLock<String>; 2] = [const { OnceLock::new() }; 2];
    let mut name = [0; 32];
    let n = k::g3_panes_name(sun, &mut name).unwrap() as usize;
    NAMES[sun as usize].get_or_init(|| String::from_utf8(name[..n].to_vec()).unwrap())
}
macro_rules! panes {
    () => {
        Panes {
            #[cfg(not(exact_baked_shaders))]
            text,
            declare: |solids, r, ids, at| {
                let first = ids.len().try_into().unwrap();
                let shadows = solids.shadowed();
                for step in 0.. {
                    let q = k::g3_panes_declare(shadows.is_some(), first, step).unwrap();
                    match q.op {
                        0 => break,
                        1 => r.back_to_front(),
                        2 => {
                            if q.count != 0 {
                                at[q.generation as usize][2] = q.first as usize;
                            }
                            let mut p = solids.colour(q.target as usize, name(q.generation));
                            if q.offset & 1 != 0 {
                                p = p.blend(Blend::Alpha);
                            }
                            if q.offset & 2 != 0 {
                                p = p.depth_write(false);
                            }
                            if q.offset & 4 != 0 {
                                p = p.back_to_front();
                            }
                            if q.offset & 8 != 0 {
                                let (sun, parts) = shadows.unwrap();
                                p = (parts.read)(p, &sun);
                            }
                            ids.push(r.pipeline(p));
                        }
                        _ => unreachable!(),
                    }
                }
            },
        }
    };
}
pub(crate) static PANES: Panes<()> = panes!();
impl<M: crate::producer::models::Moving> Panes<M> {
    pub(crate) const VALUE: Self = panes!();
}
