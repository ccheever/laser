use exact_engine_api::{Verdict, WindowIntent};

impl<const D: bool, const E: bool, const R: bool, const S: u32> Drop
    for crate::CoreEngine<D, E, R, S>
{
    fn drop(&mut self) {
        if k::ce_drop(self.window.app.is_some()).unwrap() {
            self.window
                .app
                .take()
                .unwrap()
                .unregister_window(self.view.scene.session());
        }
    }
}

impl<const D: bool, const E: bool, const R: bool, const S: u32> crate::CoreEngine<D, E, R, S>
where
    Self: crate::DataPath,
{
    pub fn set_modal_container_bounds(&mut self, group: u32, w: f32, h: f32) -> Verdict {
        let bounds =
            match k::ce_set_modal_container_bounds(R, group, w.to_bits(), h.to_bits()).unwrap() {
                0 => return Verdict::Idle,
                1 => return Verdict::AppRefused,
                2 => None,
                _ => Some((w, h)),
            };
        self.drain();
        let mut status = 0;
        if let Some(s) = &mut self.session {
            let epoch = s.reader().epoch();
            let result = s.set_modal_container_bounds(group, bounds);
            status = k::ce_windows_modal_commit(
                true,
                result.is_ok(),
                matches!(result, Ok(true)),
                s.reader().epoch() != epoch,
            )
            .unwrap();
        }
        match status {
            1 => {
                self.view.status.changed(false);
                Verdict::Accepted
            }
            2 => Verdict::CommitRefused,
            _ => Verdict::Idle,
        }
    }

    pub fn set_dual_screen(&mut self, dual: bool) {
        self.apply_fold(dual, None)
    }
    pub fn set_fold_geometry(&mut self, dual: bool, x: u32, w: u32) {
        self.apply_fold(dual, Some((x, w)))
    }
    fn apply_fold(&mut self, dual: bool, hinge: Option<(u32, u32)>) {
        let mut sample = self.viewport_sample();
        let mut f = [0; 25];
        let (w, h) = (sample.width.to_bits(), sample.height.to_bits());
        assert!(match hinge {
            None => k::ce_set_dual_screen(w, h, dual, &mut f),
            Some((x, gap)) => k::ce_set_fold_geometry(w, h, dual, x, gap, &mut f),
        }
        .unwrap());
        let v = |i: usize| f32::from_bits(f[i]);
        sample.fold = exact_engine_api::ViewportFold {
            posture: f[0] as u8,
            cols: f[1] as u8,
            rows: f[2] as u8,
            separating: f[3] != 0,
            hinge_x: v(4),
            hinge_w: v(5),
            hinge_y: v(6),
            hinge_h: v(7),
            segment_count: f[8] as u8,
            segments: std::array::from_fn(|i| {
                let j = 9 + i * 4;
                exact_engine_api::SegmentRect::new(v(j), v(j + 1), v(j + 2), v(j + 3))
            }),
        };
        let _ = self.resize_with_sample(sample);
    }

    pub fn column_rects(&self) -> Vec<exact_route::ColumnRect> {
        let g = self.window.split_geometry();
        let splits = !self.plan.route_splits.is_empty();
        let s = self.session.as_ref();
        let data = s.and_then(|s| s.route());
        let mut fallback = [0; 4];
        let mut request = |router| {
            k::ce_column_rects(
                R,
                splits,
                s.is_some(),
                data.is_some(),
                router,
                g.width_px,
                &mut fallback,
            )
            .unwrap()
        };
        let router = if request(true) == 1 {
            data.and_then(|(r, v)| r.router(v))
        } else {
            None
        };
        let rows: Vec<(u8, u32, u32, bool)> = if request(router.is_some()) == 0 {
            vec![(
                fallback[0] as u8,
                fallback[1],
                fallback[2],
                fallback[3] != 0,
            )]
        } else {
            let (r, _) = data.unwrap();
            let (x, w, rtl, ph) = crate::routing::outlet_geometry(s.unwrap(), g.width_px);
            let hinge = g.hinge.unwrap_or(exact_route::HingeRect {
                x_px: 0,
                width_px: 0,
            });
            let result = route(json!({"op":"project","router":router,"table":r.table,
                "width":g.width_px,"dual":g.dual_screen,"separating":g.hinge.is_some(),
                "x":hinge.x_px,"w":hinge.width_px,"offset":x,"outlet":w,"rtl":rtl,"placeholder":ph,
                "splits":r.splits().iter().map(|s|(s.route,s.width,s.min_width)).collect::<Vec<_>>(),
                "presentations":r.presentations().iter().map(|p|*p as u32).collect::<Vec<_>>()}));
            serde_json::from_value(result[1].clone()).unwrap()
        };
        rows.into_iter()
            .map(
                |(column, x_px, width_px, visible)| exact_route::ColumnRect {
                    column,
                    x_px,
                    width_px,
                    visible,
                },
            )
            .collect()
    }
    pub fn set_webpage_origin(&mut self, origin: Option<String>) {
        let src = origin.as_deref().unwrap_or("").as_bytes();
        let mut dst = vec![0; src.len()];
        self.window.webpage_origin =
            match k::ce_set_webpage_origin(origin.is_some(), src, &mut dst).unwrap() {
                0 => None,
                3 => Some(String::from_utf8(dst).unwrap()),
                _ => unreachable!(),
            };
        self.sync_window_target()
    }
    #[cfg(exact_host_appkit)]
    pub fn set_window_name(&mut self, name: String) {
        let mut dst = vec![0; name.len()];
        assert_eq!(
            k::ce_set_window_name(
                cfg!(debug_assertions) && self.session.is_some(),
                name.as_bytes(),
                &mut dst
            )
            .unwrap(),
            3
        );
        self.host
            .facts
            .get_or_insert_with(Default::default)
            .window_name = Some(String::from_utf8(dst).unwrap());
    }
    pub fn attach_app(
        &mut self,
        app: Arc<ExactApp>,
        primary: bool,
        wake: impl Fn() + Send + Sync + 'static,
    ) {
        let ops = k::ce_attach_app(self.window.app.is_some(), cfg!(exact_native), primary).unwrap();
        let sid = self.view.scene.session();
        if ops & 1 != 0 {
            self.window.app.take().unwrap().unregister_window(sid)
        }
        #[cfg(exact_native)]
        if ops & 2 != 0 {
            self.select_declared_back_guards()
        }
        if ops & 4 != 0 {
            self.window.seen_auth_epoch = app.auth_epoch();
            self.window.is_primary = ops & 8 != 0;
            app.register_window(sid, self.target_content_identifier(), wake);
            self.window.app = Some(app)
        }
    }
    pub fn take_window_intents(&mut self) -> Vec<WindowIntent> {
        self.sync_auth_fence();
        let n = k::ce_take_window_intents(self.window.intents.len() as u32, true).unwrap();
        self.window.intents.drain(..n as usize).collect()
    }
    pub fn pop_window_intent(&mut self) -> Option<WindowIntent> {
        self.sync_auth_fence();
        let n = k::ce_pop_window_intent(self.window.intents.len() as u32, true).unwrap();
        self.window.intents.drain(..n as usize).next()
    }
    pub fn target_content_identifier(&self) -> Option<String> {
        let data = self.session.as_ref().and_then(|s| s.route());
        if !k::ce_target_content_identifier(
            R,
            !self.url.is_empty(),
            self.session.is_some(),
            data.is_some(),
        )
        .unwrap()
        {
            return None;
        }
        data.unwrap()
            .0
            .entity_key(&self.url, None, self.window.webpage_origin.as_deref())
            .ok()
            .flatten()
    }
    pub(crate) fn sync_window_target(&self) {
        if k::ce_sync_window_target(self.window.app.is_some()).unwrap() {
            self.window
                .app
                .as_ref()
                .unwrap()
                .update_window_target(self.view.scene.session(), self.target_content_identifier())
        }
    }
    pub(crate) fn broadcast_auth_fence_if_attached(&mut self) {
        if k::ce_broadcast_auth_fence_if_attached(self.window.app.is_some()).unwrap() {
            self.window.seen_auth_epoch = self
                .window
                .app
                .as_ref()
                .unwrap()
                .broadcast_fence(self.view.scene.session(), self.url.clone())
        }
    }
    pub fn sync_auth_fence(&mut self) -> bool {
        let app = self.window.app.as_ref();
        let seen = self.seen_auth_epoch();
        if !k::ce_windows_fence_due(app.is_some(), seen, app.map_or(0, |a| a.auth_epoch())).unwrap()
        {
            return false;
        }
        let (epoch, url) = app.unwrap().fence_snapshot();
        let issued: Vec<_> = self
            .window
            .intents
            .iter()
            .map(|i| match i {
                WindowIntent::Open { issued_epoch, .. }
                | WindowIntent::Close { issued_epoch, .. } => *issued_epoch,
            })
            .collect();
        let mut keep = vec![0; issued.len()];
        let ops = k::ce_sync_auth_fence(
            seen,
            epoch,
            cfg!(exact_back_fence_active),
            self.reply_epoch.is_some(),
            R,
            self.session.is_some(),
            self.window.is_primary,
            !self.plan.route_guards.is_empty(),
            &issued,
            &mut keep,
        )
        .unwrap();
        if ops == 0 {
            return false;
        }
        if ops & 1 != 0 {
            self.window.seen_auth_epoch = epoch;
            self.queue.clear()
        }
        #[cfg(exact_back_fence_active)]
        if ops & 2 != 0 {
            self.back_fences.1.clear();
            self.back_fences.2 = Verdict::Idle
        }
        if ops & 4 != 0 {
            self.reply_epoch.as_mut().unwrap().rotate();
        }
        if ops & 8 != 0 {
            let mut mask = keep.into_iter();
            self.window.intents.retain(|_| mask.next().unwrap() != 0)
        }
        if ops & 16 != 0 {
            let _ = self.apply_local_fence_reset(&url);
        }
        if ops & 32 != 0 {
            self.window.intents.push(WindowIntent::Close {
                force: true,
                issued_epoch: epoch,
            })
        }
        true
    }
    pub fn seen_auth_epoch(&self) -> u64 {
        k::ce_seen_auth_epoch(self.window.seen_auth_epoch).unwrap()
    }
    pub fn export_nav_snapshot(&self) -> Option<Vec<u8>> {
        let s = self.session.as_ref();
        let data = s.and_then(|s| s.route());
        let app = self.window.app.as_ref();
        let mut header = [0; 3];
        if !k::ce_export_nav_snapshot(
            R,
            s.is_some(),
            data.is_some(),
            true,
            app.is_some(),
            0,
            0,
            0,
            &mut header,
        )
        .unwrap()
        {
            return None;
        }
        let (r, v) = data.unwrap();
        let router = r.router(v);
        if !k::ce_export_nav_snapshot(
            R,
            true,
            true,
            router.is_some(),
            app.is_some(),
            self.seen_auth_epoch(),
            app.map_or(0, |a| a.auth_epoch()),
            NavSnapshot::route_table_digest(&self.plan),
            &mut header,
        )
        .unwrap()
        {
            return None;
        }
        NavSnapshot {
            schema_version: header[0] as u32,
            plan_route_digest: header[1],
            auth_epoch: header[2],
            router: router.unwrap(),
        }
        .encode()
        .ok()
    }
    pub fn restore_nav_snapshot(&mut self, bytes: &[u8]) -> Result<(), String> {
        use exact_core_plan::TabGuardVerdict::*;
        let step = |stage, schema, expected, actual, session, table, guard, accepted| {
            k::ce_restore_nav_snapshot(
                stage, R, schema, expected, actual, session, table, guard, accepted,
            )
            .unwrap()
        };
        if step(0, 0, 0, 0, false, false, 0, false) == 10 {
            return Err("plan has no routes".into());
        }
        self.sync_auth_fence();
        let snap = NavSnapshot::decode(bytes)?;
        if step(1, snap.schema_version, 0, 0, false, false, 0, false) == 11 {
            return Err(format!(
                "unsupported nav snapshot schema {}",
                snap.schema_version
            ));
        }
        if step(
            2,
            0,
            NavSnapshot::route_table_digest(&self.plan),
            snap.plan_route_digest,
            false,
            false,
            0,
            false,
        ) == 12
        {
            return Err("nav snapshot route table digest mismatch".into());
        }
        let epoch = self
            .window
            .app
            .as_ref()
            .map_or(self.seen_auth_epoch(), |a| a.auth_epoch());
        let s = self.session.as_ref();
        let data = s.and_then(|s| s.route());
        match step(
            3,
            0,
            epoch,
            snap.auth_epoch,
            s.is_some(),
            data.is_some(),
            0,
            false,
        ) {
            13 => return Err("nav snapshot auth_epoch mismatch".into()),
            14 => return Err("session is not open".into()),
            15 => return Err("missing session route table".into()),
            4 => (),
            _ => unreachable!(),
        }
        let result =
            route(json!({"op":"validate","table":data.unwrap().0.table,"router":snap.router}));
        let error = result["message"].as_str();
        if step(4, 0, 0, 0, true, true, 0, error.is_none()) == 18 {
            return Err(error.unwrap().into());
        }
        let guard = match s.unwrap().check_guards_all_tabs(&snap.router) {
            Allow => 0,
            Hold => 1,
            Redirect => 2,
        };
        let hold = match step(5, 0, 0, 0, true, true, guard, false) {
            6 => false,
            7 => true,
            _ => return Err("nav snapshot rejected by route_guards".into()),
        };
        let verdict = self.apply_restored_router(snap.router, hold);
        match step(6, 0, 0, 0, true, true, guard, verdict == Verdict::Accepted) {
            0 => Ok(()),
            _ => Err(format!("failed to apply restored router: {verdict:?}")),
        }
    }
}
