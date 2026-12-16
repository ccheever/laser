// Packages and emitted links are foreign handles. The build reads or
// writes these three public fields directly. Only K edits the continuation.
pub(super) struct Selected {
    pub(super) packages: super::native_views::local::Packages,
    cell: [u32; 1],
    pub(super) clipboard_writer: bool,
    pub(super) bar_menus: bool,
    pub(super) date_picker: bool,
    links: Option<String>,
}
impl Selected {
    fn state(&self) -> u32 {
        k::at_core_snapshot(
            self.cell[0],
            self.bar_menus,
            self.date_picker,
            self.links.is_some(),
        )
        .unwrap()
    }
    pub(super) fn from_state(s: u32) -> Self {
        Self {
            packages: Default::default(),
            cell: [s],
            clipboard_writer: false,
            bar_menus: false,
            date_picker: false,
            links: None,
        }
    }
    pub(super) fn for_build(action: &BuildAction<'_>, development: bool) -> Self {
        let (tag, obs) = match action {
            BuildAction::LinkOwn(x) => (*x as u32, false),
            BuildAction::LinkObserved(x) => (*x as u32, true),
            _ => (4, false),
        };
        Self::from_state(k::at_core_initial(tag, obs, development).unwrap())
    }
    pub(super) fn of(action: &BuildAction<'_>) -> Self {
        Self::for_build(action, false)
    }
    fn flag(&self, f: u32) -> bool {
        k::at_core_traits(self.state()).unwrap() & f != 0
    }
    pub(super) fn is_core(&self) -> bool {
        self.flag(1)
    }
    pub(super) fn is_tier2(&self) -> bool {
        self.flag(2)
    }
    pub(super) fn is_dynamic_core(&self) -> bool {
        self.flag(4)
    }
    pub(super) fn observed(&self) -> bool {
        self.flag(8)
    }
    pub(super) fn is_some(&self) -> bool {
        self.flag(16)
    }
    pub(super) fn has_tier2_stress_lab(&self) -> bool {
        self.flag(32)
    }
    fn change(&mut self, op: u32, v: bool) -> bool {
        k::at_core_step(&mut self.cell, op, 0, v, false, false, false).unwrap() != 0
    }
    pub(super) fn promote_tier2(&mut self) -> bool {
        self.change(0, true)
    }
    pub(super) fn set_worlds(&mut self, v: bool) {
        self.change(1, v);
    }
    pub(super) fn set_gestures(&mut self, v: bool) {
        self.change(2, v);
    }
    pub(super) fn set_ibex_carrier(&mut self, v: bool) {
        self.change(3, v);
    }
    pub(super) fn suffix(&self) -> &'static str {
        let bytes = output(|dst| k::at_core_suffix(self.state(), dst));
        // Recover the static lifetime of the eight possible byte strings.
        [
            "",
            "-core",
            "-core-seed",
            "-tier2",
            "-core-observed",
            "-core-seed-observed",
            "-tier2-observed",
            "-dev-device",
        ]
        .into_iter()
        .find(|x| x.as_bytes() == bytes)
        .unwrap()
    }
    pub(super) fn mark(&self, sources: &mut Vec<PathBuf>) {
        sources.extend(
            words(output(|dst| k::at_core_mark(self.state(), dst)))
                .into_iter()
                .map(|p| root().join(p)),
        );
    }
    pub(super) fn link_frameworks(&self, canvas: bool, engine: bool, args: &mut Vec<String>) {
        args.extend(words(output(|dst| {
            k::at_core_frameworks(self.state(), canvas, engine, dst)
        })));
    }
    pub(super) fn named(&self, plist: String) -> String {
        text(output(|dst| {
            k::at_core_named(self.state(), plist.as_bytes(), dst)
        }))
    }
    pub(super) fn select_app_providers(
        &mut self,
        plan: &exact_plan::Plan,
        manifest: &serde_json::Value,
        standalone: bool,
    ) -> std::result::Result<(), String> {
        let calls = native_views::local::has_calls(plan);
        let views = native_views::local::has_views(plan);
        let mut step = |clip| {
            k::at_core_step(&mut self.cell, 4, clip, calls, views, standalone, false).unwrap()
        };
        if step(2) == 1 {
            return Err(error(3, ""));
        }
        let clip = clipboard::select(plan, manifest, standalone)?;
        let status = step(clip as u32);
        self.clipboard_writer = self.cell[0] & 2048 != 0;
        if status == 4 {
            return Err(error(4, ""));
        }
        Ok(())
    }
    pub(super) fn select_haptic_commands(
        &mut self,
        plan: &exact_plan::Plan,
        hooks: &swift_hooks::SwiftHooks,
    ) -> bool {
        k::at_core_step(
            &mut self.cell,
            5,
            0,
            exact_core_plan::haptic_commands_required(plan),
            hooks.resident,
            hooks.delivery != swift_hooks::DeliveryHooks::None,
            hooks.worker_engine,
        )
        .unwrap()
            != 0
    }
    fn ios_plan(&self, dev: bool, (c, t, p): (&str, &str, &str), std: bool) -> CoreArchivePlan {
        let mask = k::at_core_ios_plan(
            self.state(),
            dev,
            std,
            self.packages.calls,
            self.packages.local_views(),
        )
        .unwrap();
        let bit = |n: u32| mask & (1u32 << n) != 0;
        CoreArchivePlan {
            target: t.into(),
            catalogue: c.into(),
            piece: p.into(),
            deployment_target: None,
            development: bit(0),
            images: bit(1),
            worlds: bit(2),
            tier2: bit(3),
            gestures: bit(4),
            tier2_stress_lab: bit(5),
            literal_colours: bit(6),
            debug_info: bit(7),
            appkit_host: bit(8),
            mac_reader: bit(9),
            host_requires_std: bit(10),
            ibex_carrier: bit(11),
            app_modules: bit(12),
            app_module_views: bit(13),
            worker_haptics: bit(14),
            clipboard_writer: bit(15),
            bar_menus: bit(16),
            date_picker: bit(17),
            select_control: bit(18),
            mac_store: None,
            mac_store_sources: vec![],
        }
    }
    pub(super) fn register(
        &mut self,
        plan: &exact_plan::Plan,
        router: bool,
        images: bool,
        hints: bool,
        scene: bool,
        h: &mut String,
        r: &mut String,
    ) -> Result<()> {
        let step = k::at_core_step(
            &mut self.cell,
            6,
            0,
            images,
            exact_core_link::plan_uses_select(plan),
            self.packages.can_reuse_host(),
            false,
        )
        .unwrap();
        if step == 0 {
            return Ok(());
        }
        if step != 3 {
            let emit = if step == 2 {
                exact_core_link::emit_uikit_development
            } else {
                crate::admit::ios_links
            };
            self.links = Some(
                emit(plan, images, self.is_tier2(), hints, scene).map_err(|e| {
                    Failure::finding(
                        text(output(|dst| {
                            k::at_core_register_error(e.to_string().as_bytes(), dst)
                        })),
                        &FIX,
                    )
                })?,
            );
        }
        let [header, registry]: [String; 2] = words(output(|dst| {
            k::at_core_registry(
                self.state(),
                router,
                images,
                swift_hooks::TIER2_TEXT_C_HEADER.as_bytes(),
                swift_hooks::TIER2_STRESS_LAB_C_HEADER.as_bytes(),
                dst,
            )
        }))
        .try_into()
        .unwrap();
        *h = header;
        *r = registry;
        Ok(())
    }
    pub(super) fn emit_image_sizes(
        &self,
        images: bool,
        selected: Option<captured_inputs::CapturedInputs>,
        worker: bool,
        h: &mut String,
        r: &mut String,
    ) {
        let pair = words(output(|dst| {
            k::at_core_image_sizes(self.state(), images, selected.is_some(), worker, dst)
        }));
        if !pair.is_empty() {
            h.push_str(&pair[0]);
            r.push_str(&pair[1]);
        }
    }
}
