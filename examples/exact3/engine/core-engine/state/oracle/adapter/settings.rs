// A grant of 1 lends the existing value in this field. A zero result
// requests its empty/default representation. No grant escapes the call.
impl WindowState {
    fn state_row(&self) -> [u64; 17] {
        let mut r = [
            1,
            self.env.is_some() as u64,
            self.rooted as u64,
            self.back_to_first_tab as u64,
            self.webpage_origin.is_some() as u64,
            !self.intents.is_empty() as u64,
            !self.surface_messages.is_empty() as u64,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            self.points.is_some() as u64,
            1,
            1,
        ];
        #[cfg(not(exact_core_no_std))]
        r[7..14].copy_from_slice(&[
            self.app.is_some() as u64,
            self.seen_auth_epoch,
            self.is_primary as u64,
            self.local_app_scheme as u64,
            !self.pending_host_commands.is_empty() as u64,
            !self.resolved_host_commands.is_empty() as u64,
            self.in_flight_host_commands.is_some() as u64,
        ]);
        r
    }

    pub(super) fn new(viewport: Constraints, body: BodyFont, points: Option<[f32; 2]>) -> Self {
        Self::materialize(None, viewport, body, points)
    }

    #[cfg(not(exact_core_no_std))]
    pub(super) fn sibling(&self) -> Self {
        Self::materialize(Some(self), self.viewport, self.body, self.points)
    }

    fn materialize(
        old: Option<&Self>,
        viewport: Constraints,
        body: BodyFont,
        points: Option<[f32; 2]>,
    ) -> Self {
        let mut r = old.map(Self::state_row).unwrap_or_default();
        r[0] = 1;
        r[14] = points.is_some() as u64;
        r[16] = 1;
        assert_eq!(
            state_k::ce_state_window_copy(old.is_some(), &mut r).unwrap(),
            0
        );
        assert_eq!(
            (r[0], r[5], r[6], r[11], r[12], r[13], r[16]),
            (1, 0, 0, 0, 0, 0, 1)
        );
        Self {
            viewport,
            body,
            points: points.filter(|_| r[14] != 0),
            env: old.filter(|_| r[1] != 0).and_then(|w| w.env.clone()),
            rooted: r[2] != 0,
            back_to_first_tab: r[3] != 0,
            webpage_origin: old
                .filter(|_| r[4] != 0)
                .and_then(|w| w.webpage_origin.clone()),
            intents: Vec::new(),
            surface_messages: Vec::new(),
            #[cfg(not(exact_core_no_std))]
            app: old.filter(|_| r[7] != 0).and_then(|w| w.app.clone()),
            #[cfg(not(exact_core_no_std))]
            seen_auth_epoch: r[8],
            #[cfg(not(exact_core_no_std))]
            is_primary: r[9] != 0,
            #[cfg(not(exact_core_no_std))]
            local_app_scheme: r[10] as u8,
            #[cfg(not(exact_core_no_std))]
            pending_host_commands: Vec::new(),
            #[cfg(not(exact_core_no_std))]
            resolved_host_commands: Vec::new(),
            #[cfg(not(exact_core_no_std))]
            in_flight_host_commands: None,
            insets: old.filter(|_| r[15] != 0).map_or([0; 4], |w| w.insets),
        }
    }

    pub(super) fn layout_env(&self) -> exact_core::layout_seam::LayoutEnv {
        let dims = [
            self.viewport.width,
            self.viewport.height,
            self.insets[0],
            self.insets[1],
            self.insets[2],
            self.insets[3],
        ];
        let points = self.points.map(|p| p.map(f32::to_bits));
        let boxed = self.env.as_ref().map(|_| [0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
        let mut dst = [0; 10];
        assert_eq!(
            state_k::ce_layout_env(
                boxed.as_ref().map_or(&[], |a| &a[..]),
                &dims,
                points.as_ref().map_or(&[], |a| &a[..]),
                &mut dst
            )
            .unwrap(),
            0
        );
        if dst[6] != 0 {
            return self.env.as_ref().unwrap().env;
        }
        exact_core::layout_seam::LayoutEnv {
            viewport: [dst[0], dst[1]].map(f32::from_bits),
            safe_area: [dst[2], dst[3], dst[4], dst[5]].map(f32::from_bits),
            ..Default::default()
        }
    }

    fn setting(&self, tag: u32) -> u32 {
        let e = self.env.as_ref();
        state_k::ce_state_setting(
            e.is_some(),
            e.map_or(0, |b| b.preferences),
            e.map_or(0, |b| b.font.to_bits()),
            self.body.points().to_bits(),
            tag,
        )
        .unwrap()
    }

    pub(super) fn preferences(&self) -> u32 {
        self.setting(0)
    }
    pub(super) fn font_points(&self) -> f32 {
        f32::from_bits(self.setting(1))
    }
    pub(super) fn fold(&self) -> exact_core::layout_seam::ViewportFold {
        if self.setting(2) != 0 {
            self.env.as_ref().unwrap().env.fold
        } else {
            exact_core::layout_seam::ViewportFold::continuous()
        }
    }

    pub(super) fn split_geometry(&self) -> exact_route::ViewportGeometry {
        self.split_geometry_at(self.viewport)
    }

    pub(super) fn split_geometry_at(&self, viewport: Constraints) -> exact_route::ViewportGeometry {
        let fold = self.fold();
        let mut split = vec![fold.hinge_x.to_bits(), fold.hinge_w.to_bits()];
        if let (Some(l), Some(r)) = (fold.segment(0, 0), fold.segment(1, 0)) {
            split.extend([l.x, l.width, r.x, r.width].map(f32::to_bits));
        }
        let mut g = [0; 4];
        assert_eq!(
            state_k::ce_state_geometry(
                viewport.width,
                fold.cols as u32,
                fold.separating,
                &split,
                &mut g
            )
            .unwrap(),
            0
        );
        exact_route::ViewportGeometry {
            width_px: g[0],
            dual_screen: g[1] != 0,
            hinge: (g[2] != 0).then_some(exact_route::HingeRect {
                x_px: g[2],
                width_px: g[3],
            }),
        }
    }
}

impl HostConfig {
    fn state_row(&self) -> [u64; 10] {
        let mut r = [
            self.facts.is_some() as u64,
            1,
            1f32.to_bits() as u64,
            0,
            0,
            self.column as u64,
            0,
            0,
            self.native_button_sizing as u64,
            self.border_grid.is_some() as u64,
        ];
        #[cfg(exact_host_appkit)]
        {
            r[2] = self.text_scale.get().to_bits() as u64;
        }
        #[cfg(exact_tier2_text)]
        {
            r[3] = self.tier2_driver.is_some() as u64;
            r[4] = self.tier2_handle.is_some() as u64;
        }
        #[cfg(not(exact_core_no_std))]
        {
            r[6] = !self.image_intrinsics.is_empty() as u64;
            r[7] = self.platform_dark as u64;
        }
        r
    }

    pub(super) fn new(measure: exact_core::layout_seam::MeasurePoints, column: usize) -> Self {
        Self::materialize(None, measure, column)
    }

    #[cfg(not(exact_core_no_std))]
    pub(super) fn sibling(&self) -> Self {
        Self::materialize(Some(self), self.measure.clone(), self.column)
    }

    fn materialize(
        old: Option<&Self>,
        measure: exact_core::layout_seam::MeasurePoints,
        column: usize,
    ) -> Self {
        let mut r = old.map(Self::state_row).unwrap_or_default();
        r[1] = 1;
        r[5] = column as u64;
        assert_eq!(
            state_k::ce_state_host_copy(old.is_some(), &mut r).unwrap(),
            0
        );
        assert_eq!((r[1], r[3], r[4], r[6]), (1, 0, 0, 0));
        Self {
            facts: old.filter(|_| r[0] != 0).and_then(|h| h.facts.clone()),
            measure,
            #[cfg(exact_host_appkit)]
            text_scale: alloc::rc::Rc::new(core::cell::Cell::new(f32::from_bits(r[2] as u32))),
            #[cfg(exact_tier2_text)]
            tier2_driver: None,
            #[cfg(exact_tier2_text)]
            tier2_handle: None,
            column: r[5] as usize,
            #[cfg(not(exact_core_no_std))]
            image_intrinsics: Default::default(),
            #[cfg(not(exact_core_no_std))]
            platform_dark: r[7] != 0,
            native_button_sizing: r[8] != 0,
            border_grid: old.filter(|_| r[9] != 0).and_then(|h| h.border_grid),
        }
    }

    pub(super) fn session_inputs(
        &mut self,
        scene_session: u64,
        window: &WindowState,
    ) -> SessionInputs {
        let mut r = [0; 12];
        let pref = window.env.as_ref().map_or(0, |b| b.preferences);
        assert_eq!(
            state_k::ce_state_session(
                &self.state_row(),
                &window.state_row(),
                pref,
                scene_session,
                &mut r
            )
            .unwrap(),
            0,
            "kernel font column"
        );
        let mut inputs = SessionInputs::with_column(r[0], r[1] as usize).unwrap();
        assert_eq!((r[2], r[3], r[5]), (1, 1, 1));
        #[cfg(not(exact_host_appkit))]
        {
            inputs.measure = Some(self.measure.clone());
        }
        #[cfg(exact_host_appkit)]
        {
            let measure = self.measure.clone();
            let scale = self.text_scale.clone();
            inputs.measure = Some(alloc::rc::Rc::new(move |request| {
                let mut reply = 0;
                let mut slot = [0; 5];
                assert_eq!(
                    state_k::ce_state_hook_begin(&mut slot, scene_session, 2, 1).unwrap(),
                    3
                );
                let serial = slot[1];
                let mut metrics = measure(request);
                assert_eq!(
                    state_k::ce_state_hook_finish(
                        &mut slot,
                        serial,
                        scene_session,
                        2,
                        1,
                        0,
                        1,
                        metrics[0].to_bits(),
                        scale.get().to_bits(),
                        &mut reply
                    )
                    .unwrap(),
                    0
                );
                metrics[0] = f32::from_bits(reply);
                metrics
            }));
        }
        inputs.body = window.body;
        inputs.viewport_points = window.points.filter(|_| r[4] != 0);
        inputs.insets = window.insets;
        inputs.layout_env = window.env.as_ref().filter(|_| r[6] != 0).map(|e| e.env);
        inputs.viewport_preferences = r[7] as u32;
        inputs.native_button_sizing = r[8] != 0;
        inputs.border_grid = self.border_grid.filter(|_| r[9] != 0);
        #[cfg(exact_tier2_text)]
        {
            let mut slot = [0; 5];
            match state_k::ce_state_hook_begin(&mut slot, r[0], 1, r[11] as u32).unwrap() {
                0 => {}
                3 => {
                    let serial = slot[1];
                    let mut reply = 0;
                    self.tier2_driver.as_mut().unwrap().apply(&mut inputs);
                    assert_eq!(
                        state_k::ce_state_hook_finish(
                            &mut slot, serial, r[0], 1, 1, 0, 1, 0, 0, &mut reply
                        )
                        .unwrap(),
                        0
                    );
                }
                _ => panic!("invalid tier two request"),
            }
        }
        inputs
    }
}

fn state_release_room<T>(list: &mut Vec<T>) {
    let keep = state_k::ce_state_release_room(list.capacity() as u64, list.len() as u64).unwrap();
    if keep < list.capacity() as u64 {
        list.shrink_to(keep as usize);
    }
}
