include!(concat!(env!("LINK_LIB"), "/literals.rs"));

fn strings_from_k(raw: &[u8], sources: &mut Vec<PathBuf>) {
    if !raw.is_empty() {
        sources.extend(
            raw.split(|v| *v == 0)
                .map(|s| root().join(std::str::from_utf8(s).unwrap())),
        );
    }
}

impl swift_hooks::SwiftHooks {
    pub(super) fn select_foreground_blur(
        &self,
        plan: &exact_plan::Plan,
        universal: bool,
        out: &mut String,
        sources: &mut Vec<PathBuf>,
    ) {
        let raw = paths::bytes(|d| {
            k::at_link_blur(
                universal,
                exact_core_link::plan_uses_foreground_blur(plan),
                self.tier2_text,
                d,
            )
        });
        let i = raw.iter().rposition(|v| *v == 0).unwrap();
        strings_from_k(&raw[..i], sources);
        out.push_str(std::str::from_utf8(&raw[i + 1..]).unwrap());
    }
}

pub(super) fn text_sources(
    sources: &mut Vec<PathBuf>,
    text_styles: bool,
    typography: bool,
    plan: &exact_plan::Plan,
    reloadable: bool,
) {
    let trim = binding(plan, true, exact_schema::StyleId::TextBoxTrim as u32);
    let mut data = [0; 512];
    let n = k::at_link_text(text_styles, typography, reloadable, trim, &mut data).unwrap();
    strings_from_k(&data[..n as usize], sources);
}

pub(super) fn switch_hooks(colour_scopes: bool) -> String {
    String::from_utf8(paths::bytes(|d| {
        k::at_link_hook(2 + colour_scopes as u32, d)
    }))
    .unwrap()
}

impl CapturedInputs {
    pub fn prefix(self) -> &'static str {
        prefix(false)
    }
    pub fn image_prefix(self) -> &'static str {
        prefix(true)
    }
}

fn prefix(image: bool) -> &'static str {
    let raw = paths::bytes(|d| k::at_link_prefix(image, d));
    [CLOCK_PREFIX, IMAGE_PREFIX]
        .into_iter()
        .find(|s| s.as_bytes() == raw)
        .unwrap()
}

fn binding(plan: &exact_plan::Plan, style: bool, key: u32) -> bool {
    let mut rows = Vec::new();
    for b in plan.bindings.iter() {
        let kind = match b.kind {
            exact_plan::BindingKind::Style => 1,
            exact_plan::BindingKind::Prop => 2,
            _ => 0,
        };
        let disabled = !style
            && kind == 2
            && matches!(
                exact_core_plan::literal_value(plan, &b),
                Some(exact_plan::Value::Bool(false))
            );
        rows.extend([kind, b.id as u32, disabled as u32]);
    }
    k::at_link_bindings(style, &rows, key).unwrap()
}

pub(super) fn deployment_target(
    simulator: bool,
    app: Option<&contract::Manifest>,
) -> Result<(String, String)> {
    let field = app.and_then(|m| m.json.pointer("/host/ios/minimumOS"));
    let (kind, v) = match field {
        None => (0, ""),
        Some(serde_json::Value::String(v)) => (1, v.as_str()),
        _ => (2, ""),
    };
    let answer = String::from_utf8(paths::bytes(|d| {
        k::at_link_deployment(simulator, kind, v.as_bytes(), d)
    }))
    .unwrap();
    match answer.split_once('\0') {
        Some((a, b)) => Ok((a.to_string(), b.to_string())),
        None => Err(answer.into()),
    }
}

pub(super) fn select_opt_in_hosts(
    plan: &exact_plan::Plan,
    app_dir: &Path,
    canvas: bool,
    resident: bool,
    dynamic_core: bool,
    sources: &mut Vec<PathBuf>,
    own: &mut core_product::Selected,
) -> Result<OptInHosts> {
    let stage = |step: u32, facts: u32, src: &mut Vec<PathBuf>| -> Result<u32> {
        let mut row = [0; 512];
        let mut flags = [0];
        let n = k::at_link_hosts(
            step,
            canvas,
            resident,
            dynamic_core,
            facts,
            &mut flags,
            &mut row,
        )
        .unwrap();
        let raw = &row[..n as usize];
        if flags[0] >> 31 != 0 {
            return Err(std::str::from_utf8(raw).unwrap().to_string().into());
        }
        strings_from_k(raw, src);
        Ok(flags[0])
    };
    let controls = binding(plan, false, exact_schema::PropId::Controls as u32);
    let video = stage(
        0,
        exact_core_link::plan_uses_video(plan) as u32 | (controls as u32) << 1,
        sources,
    )? != 0;
    own.packages = native_views::select(plan, app_dir, canvas, resident)?;
    let all = resident || dynamic_core;
    let widgets = stage(
        1,
        own.packages.views as u32
            | (crate::selection::select_control(plan, canvas, all) as u32) << 1
            | (crate::selection::slider(plan, canvas, all) as u32) << 2
            | (crate::selection::switch_control(plan, canvas, all) as u32) << 3
            | (crate::selection::date_picker(plan, canvas, all) as u32) << 4,
        sources,
    )?;
    let material = stage(2, exact_core_link::plan_uses_material(plan) as u32, sources)? != 0;
    let uses_transform = crate::selection::uses_box_transforms(plan);
    let (box_shadow, transform, scroll_edge) = swift_hooks::window_hooks::attach_effect_hosts(
        plan,
        canvas,
        resident,
        dynamic_core,
        uses_transform,
        sources,
    );
    let motion = super::motion::select(plan, canvas, resident, dynamic_core, sources)?;
    let flags = stage(
        3,
        exact_core_link::plan_uses_refresh(plan) as u32
            | (exact_core_link::plan_uses_native_tab_bar(plan) as u32) << 1,
        sources,
    )?;
    let app_fonts = exact_apple_stamp::plist::collect_bundled_fonts(app_dir, plan);
    let custom_fonts = stage(
        4,
        (!app_fonts.is_empty()) as u32
            | (exact_core_link::plan_uses_custom_fonts(plan) as u32) << 1
            | (exact_core_link::plan_uses_font_typography(plan) as u32) << 2,
        sources,
    )? != 0;
    Ok(OptInHosts {
        video,
        native_views: widgets & 1 != 0,
        select_control: widgets & 2 != 0,
        slider: widgets & 4 != 0,
        switch_control: widgets & 8 != 0,
        date_picker: widgets & 16 != 0,
        material,
        box_shadow,
        uses_transform,
        transform,
        scroll_edge,
        refresh: flags & 1 != 0,
        motion,
        native_tab_bar: flags & 2 != 0,
        custom_fonts,
        app_fonts,
    })
}
