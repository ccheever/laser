use exact_core::style_ir::BodyFont;
use exact_core::layout_seam::LayoutEnv;
use exact_core_eval::routes::{HingeRect, ViewportGeometry};
use super::port::native::ffi as resize_api;

fn pair(geometry: Option<ViewportGeometry>) -> [u64; 2] {
    geometry.map_or([0, 0], |g| [
        1<<63 | u64::from(g.dual_screen)<<32 | u64::from(g.hinge.is_some())<<33 | u64::from(g.width_px),
        g.hinge.map_or(0, |h| u64::from(h.x_px) | u64::from(h.width_px)<<32),
    ])
}

impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    fn resize_transaction(
        &mut self, roots: &[SlotId], space: Constraints, host: BodyFont, points: [f32; 2],
        sample: Option<exact_core_data::viewport::Sample>, env: Option<LayoutEnv>,
        offered: Option<ViewportGeometry>,
        change: impl FnOnce(&mut exact_core::Turn<'_>) -> Result<(), exact_core::CoreFault>,
    ) -> Result<(), super::ActionError> {
        let body = self.state.effective(host)?;
        let whole = sample.is_some();
        let edit = move |turn: &mut exact_core::Turn<'_>| -> Result<(), exact_core::CoreFault> {
            let mut change = Some(change);
            let mut ids = roots.iter();
            for position in 0.. {
                match resize_api::cp_session_resize_edit(whole, env.is_some(), roots.len() as u64, position).unwrap() {
                    0 => return Ok(()),
                    1 => change.take().unwrap()(turn)?,
                    2 => turn.set_font_viewport(points)?,
                    3 => turn.set_layout_env(env.unwrap())?,
                    4 => turn.set_body_font(roots, body)?,
                    5 => turn.constrain_root(*ids.next().unwrap(), space)?,
                    request => panic!("resize edit {request}"),
                }
            }
            unreachable!()
        };
        let old = self.state.as_ref().and_then(|s| s.split_geometry);
        let [a,b] = pair(old);
        let [c,d] = pair(offered);
        let mut words = [a,b,c,d];
        let stage = resize_api::cp_session_resize_geometry(
            space.width, self.plan.router.is_some(), self.state.as_ref().is_some(), whole, &mut words,
        ).unwrap();
        let staged = match stage {
            0 => None,
            1 => {
                let [bits, hinge, _, _] = words;
                let next = ViewportGeometry {
                    width_px: bits as u32, dual_screen: bits & (1<<32) != 0,
                    hinge: (bits & (1<<33) != 0).then_some(HingeRect {
                        x_px: hinge as u32, width_px: (hinge>>32) as u32,
                    }),
                };
                self.state.as_mut().unwrap().split_geometry = Some(next);
                Some(next)
            }
            code => panic!("resize geometry {code}"),
        };
        let previous = if DATA {
            self.state.as_mut().and_then(|s| s.data.as_mut())
                .and_then(|data| data.viewport_sample_mut()).and_then(|current| match sample {
                    Some(next) => super::port::resize(current, &super::port::sample_words(&next), host.points()),
                    None => super::port::resize(current, &points.map(f32::to_bits), host.points()),
                })
        } else { None };
        let path = |failed| resize_api::cp_session_resize_path(stage == 1, previous.is_some(), failed).unwrap();
        let mut saved = None;
        let mut pane_trial = false;
        let result = match path(false) {
            1 => self.core.turn(edit).map_err(super::ActionError::Core),
            2 => self.settle(&Default::default(), |_, state| {
                let data = state.data.as_ref().expect("viewport source");
                super::port::refresh_rows(data.sampled_rows())
            }, |turn, _| edit(turn)).map(drop),
            3 => {
                let state = self.state.as_mut().unwrap();
                saved = Some(state.split_saved_styles.clone());
                self.core.turn(|turn| {
                    state.session_port.as_ref().unwrap().pane_begin()?;
                    pane_trial = true;
                    edit(turn)?;
                    super::splits::apply_column_styles(&self.plan, state, None, turn, staged.unwrap())?;
                    Ok(())
                }).map_err(super::ActionError::Core)
            }
            code => panic!("resize route {code}"),
        };
        if pane_trial {
            self.port.pane_finish(result.is_ok());
        }
        let restore = path(result.is_err());
        if restore & 4 != 0 { self.state.as_mut().unwrap().split_geometry = old; }
        if restore & 8 != 0 { self.state.as_mut().unwrap().split_saved_styles = saved.unwrap(); }
        if restore & 16 != 0 {
            *self.state.as_mut().unwrap().data.as_mut().unwrap().viewport_sample_mut().unwrap() = previous.unwrap();
        }
        self.state.resized(host, result)
    }
}
