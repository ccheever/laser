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
        let admission =
            k::ce_set_modal_container_bounds(R, group, w.to_bits(), h.to_bits()).unwrap();
        let result = drive(
            op::MODAL,
            admission as u64,
            |request, _, payload| match request {
                op::DRAIN => {
                    self.drain();
                    Ok((self.session.is_some() as u64, 0))
                }
                op::COMMIT => {
                    let s = self.session.as_mut().unwrap();
                    let epoch = s.reader().epoch();
                    let answer =
                        s.set_modal_container_bounds(group, (payload == 3).then_some((w, h)));
                    let code = k::ce_windows_modal_commit(
                        true,
                        answer.is_ok(),
                        matches!(answer, Ok(true)),
                        s.reader().epoch() != epoch,
                    )
                    .unwrap();
                    Ok((code as u64, 0))
                }
                op::CHANGED => {
                    self.view.status.changed(false);
                    Ok((0, 0))
                }
                _ => unreachable!(),
            },
        )
        .unwrap();
        match result {
            0 => Verdict::Idle,
            1 => Verdict::Accepted,
            2 => Verdict::CommitRefused,
            3 => Verdict::AppRefused,
            _ => unreachable!(),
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
        let mut dst = Vec::new();
        let mut result = None;
        for src in parts(origin.as_deref().unwrap_or("")) {
            let at = dst.len();
            dst.resize(at + src.len(), 0);
            result = match k::ce_set_webpage_origin(origin.is_some(), src, &mut dst[at..]).unwrap()
            {
                0 => None,
                3 => Some(()),
                _ => unreachable!(),
            };
        }
        self.window.webpage_origin = result.map(|_| String::from_utf8(dst).unwrap());
        self.sync_window_target()
    }
    #[cfg(exact_host_appkit)]
    pub fn set_window_name(&mut self, name: String) {
        let mut dst = vec![0; name.len()];
        let mut at = 0;
        for src in parts(&name) {
            assert_eq!(
                k::ce_set_window_name(
                    cfg!(debug_assertions) && self.session.is_some(),
                    src,
                    &mut dst[at..at + src.len()]
                )
                .unwrap(),
                3
            );
            at += src.len();
        }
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
        let mask =
            k::ce_attach_app(self.window.app.is_some(), cfg!(exact_native), primary).unwrap();
        let sid = self.view.scene.session();
        let mut wake = Some(wake);
        let mut target = None;
        drive(op::ATTACH, mask as u64, |request, _, payload| {
            match request {
                op::DETACH => self.window.app.take().unwrap().unregister_window(sid),
                #[cfg(exact_native)]
                op::SELECT => self.select_declared_back_guards(),
                op::ADOPT => {
                    self.window.seen_auth_epoch = app.auth_epoch();
                    self.window.is_primary = payload != 0;
                }
                op::TARGET => target = self.target_content_identifier(),
                op::INSTALL => {
                    app.register_window(sid, target.take(), wake.take().unwrap());
                    self.window.app = Some(app.clone());
                }
                _ => unreachable!(),
            }
            Ok((0, 0))
        })
        .unwrap();
    }
    fn transfer_intents(&mut self, job: u32) -> Vec<WindowIntent> {
        let mut result = Vec::new();
        drive(job, 0, |request, _, payload| match request {
            op::REFRESH => {
                self.sync_auth_fence();
                Ok((self.window.intents.len() as u64, 0))
            }
            op::TRANSFER => {
                result.extend(self.window.intents.drain(..payload as usize));
                Ok((0, 0))
            }
            _ => unreachable!(),
        })
        .unwrap();
        result
    }
    pub fn take_window_intents(&mut self) -> Vec<WindowIntent> {
        self.transfer_intents(op::TAKE)
    }
    pub fn pop_window_intent(&mut self) -> Option<WindowIntent> {
        self.transfer_intents(op::POP).pop()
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
        let due = k::ce_windows_fence_due(app.is_some(), seen, app.map_or(0, |a| a.auth_epoch()))
            .unwrap();
        let mut snapshot = (0, String::new());
        let mut keep = Vec::new();
        drive(op::SYNC, due as u64, |request, _, _| {
            match request {
                op::SYNC => {
                    snapshot = self.window.app.as_ref().unwrap().fence_snapshot();
                    let issued: Vec<_> = self
                        .window
                        .intents
                        .iter()
                        .map(|i| match i {
                            WindowIntent::Open { issued_epoch, .. }
                            | WindowIntent::Close { issued_epoch, .. } => *issued_epoch,
                        })
                        .collect();
                    keep.resize(issued.len(), 0);
                    let mut actions;
                    let mut at = 0;
                    loop {
                        let end = (at + PAGE).min(issued.len());
                        actions = k::ce_sync_auth_fence(
                            seen,
                            snapshot.0,
                            cfg!(exact_back_fence_active),
                            self.reply_epoch.is_some(),
                            R,
                            self.session.is_some(),
                            self.window.is_primary,
                            !self.plan.route_guards.is_empty(),
                            &issued[at..end],
                            &mut keep[at..end],
                        )
                        .unwrap();
                        if end == issued.len() {
                            break;
                        }
                        at = end;
                    }
                    return Ok((actions as u64, 0));
                }
                op::CLEAR => {
                    self.window.seen_auth_epoch = snapshot.0;
                    self.queue.clear();
                }
                #[cfg(exact_back_fence_active)]
                op::BACK => {
                    self.back_fences.1.clear();
                    self.back_fences.2 = Verdict::Idle;
                }
                op::ROTATE => {
                    self.reply_epoch.as_mut().unwrap().rotate();
                }
                op::FILTER => {
                    let mut mask = keep.iter();
                    self.window.intents.retain(|_| *mask.next().unwrap() != 0);
                }
                op::RESET => {
                    let _ = self.apply_local_fence_reset(&snapshot.1);
                }
                op::FORCE => self.window.intents.push(WindowIntent::Close {
                    force: true,
                    issued_epoch: snapshot.0,
                }),
                _ => unreachable!(),
            }
            Ok((0, 0))
        })
        .unwrap()
            != 0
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
        let mut snap = None;
        let mut message = None;
        let mut verdict = Verdict::Idle;
        let answer = drive(op::RESTORE, R as u64, |request, _, payload| match request {
            op::REFRESH => {
                self.sync_auth_fence();
                let s = self.session.as_ref();
                let route = s.and_then(|s| s.route());
                Ok((
                    1 | ((s.is_some() as u64) << 1) | ((route.is_some() as u64) << 2),
                    0,
                ))
            }
            op::DECODE => match NavSnapshot::decode(bytes) {
                Ok(decoded) => {
                    let schema = decoded.schema_version;
                    snap = Some(decoded);
                    Ok((schema as u64, 0))
                }
                Err(e) => {
                    message = Some(e);
                    Err(3)
                }
            },
            op::DIGEST => Ok((
                snap.as_ref().unwrap().plan_route_digest,
                NavSnapshot::route_table_digest(&self.plan),
            )),
            op::EPOCH => Ok((
                snap.as_ref().unwrap().auth_epoch,
                self.window
                    .app
                    .as_ref()
                    .map_or(self.seen_auth_epoch(), |a| a.auth_epoch()),
            )),
            op::VALIDATE => {
                let (r, _) = self.session.as_ref().unwrap().route().unwrap();
                let result = route(
                    json!({"op":"validate","table":r.table,"router":snap.as_ref().unwrap().router}),
                );
                message = result["message"].as_str().map(str::to_owned);
                Ok((message.is_none() as u64, 0))
            }
            op::GUARD => {
                let guard = self
                    .session
                    .as_ref()
                    .unwrap()
                    .check_guards_all_tabs(&snap.as_ref().unwrap().router);
                Ok((
                    match guard {
                        Allow => 0,
                        Hold => 1,
                        Redirect => 2,
                    },
                    0,
                ))
            }
            op::APPLY => {
                verdict = self.apply_restored_router(snap.take().unwrap().router, payload != 0);
                Ok(((verdict == Verdict::Accepted) as u64, 0))
            }
            _ => unreachable!(),
        });
        match answer {
            Ok(0) => Ok(()),
            Ok(10) => Err("plan has no routes".into()),
            Ok(11) => Err(format!(
                "unsupported nav snapshot schema {}",
                snap.unwrap().schema_version
            )),
            Ok(12) => Err("nav snapshot route table digest mismatch".into()),
            Ok(13) => Err("nav snapshot auth_epoch mismatch".into()),
            Ok(14) => Err("session is not open".into()),
            Ok(15) => Err("missing session route table".into()),
            Ok(16) => Err("nav snapshot rejected by route_guards".into()),
            Ok(17) => Err(format!("failed to apply restored router: {verdict:?}")),
            Ok(18) | Err(3) => Err(message.unwrap()),
            _ => unreachable!(),
        }
    }
}
