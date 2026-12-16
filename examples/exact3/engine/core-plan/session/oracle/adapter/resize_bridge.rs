use exact_core::style_ir::BodyFont;
use exact_core::layout_seam::LayoutEnv;
use exact_core_eval::routes::ViewportGeometry;
use super::port::native::ffi as resize_api;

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
        let staged = self.port.split_resize(offered, self.plan.router.is_some(), whole, space.width);
        let previous = if DATA {
            self.state.as_mut().and_then(|s| s.data.as_mut())
                .and_then(|data| data.viewport_sample_mut()).and_then(|current| match sample {
                    Some(next) => super::port::resize(current, &super::port::sample_words(&next), host.points()),
                    None => super::port::resize(current, &points.map(f32::to_bits), host.points()),
                })
        } else { None };
        let path = |failed| resize_api::cp_session_resize_path(staged.is_some(), previous.is_some(), failed).unwrap();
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
        if staged.is_some() { self.port.split_finish(restore & 4 == 0); }
        if restore & 8 != 0 { self.state.as_mut().unwrap().split_saved_styles = saved.unwrap(); }
        if restore & 16 != 0 {
            *self.state.as_mut().unwrap().data.as_mut().unwrap().viewport_sample_mut().unwrap() = previous.unwrap();
        }
        self.state.resized(host, result)
    }
}
