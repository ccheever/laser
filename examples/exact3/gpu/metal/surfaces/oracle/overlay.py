from pathlib import Path
from overlay_tools import binding, replace, section, controls


def overlay(tree):
    root=tree/"metal/src"
    device=root/"lib.rs"
    replace(device,"layers: BTreeMap<SurfaceId, MetalSurface>,","layers: Layers,")
    replace(device,"layers: BTreeMap::new(),","layers: Layers::default(),")
    device.write_text(device.read_text()+binding("layers")+Path("shared/adapter/layers.rs").read_text())
    section(root/"host.rs","impl DeviceThread {","impl MetalDevice {",
            binding("surfaces")+Path("surfaces/oracle/adapter/host.rs").read_text())
    section(root/"window.rs", "    pub fn unseen(self)", "impl MetalDevice {", """
    pub fn unseen(self) -> Option<&'static str> {
        match gm_surfaces::gm_surfaces_unseen(self.present,self.on_console,self.asleep).unwrap() {
            0 => None,
            1 => Some("no window server session"),
            2 => Some("the session is not on the console"),
            3 => Some("the display is asleep"),
            _ => unreachable!(),
        }
    }
}
"""+binding("surfaces"))
    host=root/"host.rs"
    replace(host,"if MainThreadMarker::new().is_none() {",
            "if !gm_surfaces::gm_surfaces_release(MainThreadMarker::new().is_some()).unwrap() {")
    for session,anchor,code in [("true","!self.thread.host",1),("false","self.adapter != host.adapter",2)]:
        replace(host,"if "+anchor+" {",f"""if gm_surfaces::gm_surfaces_host({session}, self.thread.host,
            self.adapter.backend, self.adapter.vendor, self.adapter.device,
            host.adapter.backend, host.adapter.vendor, host.adapter.device).unwrap() == {code} {{""")
    p=root/"surface.rs"
    section(p,"    config: MetalSurfaceConfig,\n    mismatches: u8,", "    pub(super) window_size:",
            "    state: gm_surface::GmSurfaceState,\n    format: Format,")
    section(p,"    fn next_drawable(&self)", "    pub(super) fn check_size(",
            Path("shared/adapter/drawable.rs").read_text())
    section(p,"                config,\n                visible,\n                mismatches: 0,", "                window_size: None,", """
                format: config.format,
                state: {
                    let mut state = gm_surface::GmSurfaceState::default();
                    gm_surface::gm_surface_open(&mut state, surface.0, config.width, config.height,
                        visible, config.allows_next_drawable_timeout).unwrap();
                    state
                },""")
    replace(p,"        s.visible = visible;", "        gm_surface::gm_surface_show(&mut s.state, visible).unwrap();")
    replace(p,"!self.config.allows_next_drawable_timeout","!self.state.timeout")
    replace(p,"self.config.allows_next_drawable_timeout = true;", "gm_surface::gm_surface_timeout(&mut self.state).unwrap();")
    section(p,"        if (s.config.width, s.config.height)", "        let held = std::mem::take(&mut s.source);",
            "        gm_surface::gm_surface_resize(&mut s.state, width, height).unwrap();")
    replace(p,"if (!hosted && width.min(height) == 0) || width.max(height) > self.max_dimension {",
            "if !gm_surfaces::gm_surfaces_extent(width,height,self.max_dimension,hosted).unwrap() {")
    section(p,"        let converted = desc.format", '            return Err(\n                "present texture differs',
            """        if !gm_surfaces::gm_surfaces_present(desc.size.width,desc.size.height,
            layer.config.width,layer.config.height,desc.format as u32,layer.config.format as u32,
            layer.layer.hosted(),self.conversion.is_some()).unwrap() {""")
    section(p,"        if layer != self.layer.pointer()", "                if let pacing::Paced::Link(pacer)",
            """        let same=layer==self.layer.pointer();
        let (width,height)=if same {(texture.width(),texture.height())}else{(0,0)};
        let action=gm_surface::gm_surface_observe(&mut self.state,same,any_extent,self.layer.hosted(),
            width as u64,height as u64).unwrap();
        if action!=3 {
            if action!=0 {""")
    section(p,"                self.mismatches = self.mismatches.saturating_add(1);",
            "                    self.submitted();","                if action==2 {")
    replace(p,"        self.mismatches = 0;\n        if texture.pixelFormat()", "        if texture.pixelFormat()")
    text=p.read_text().replace("self.config.format","self.format").replace("layer.config.format","layer.format")
    text=text.replace("self.config.","self.state.").replace("layer.config.","layer.state.")
    p.write_text(text+binding("surfaces")+binding("surface"))


def bypass(tree,cargo,run):
    return controls(tree,cargo,run,"layers",[
        ("lib.rs","        gm_layers::gm_layers_find", "        return usize::MAX;","surface","layer_presents_on_the_frame_command_buffer"),
        ("lib.rs","        let capacity = gm_layers::gm_layers_capacity", "        return None;","surface","layer_presents_on_the_frame_command_buffer"),
        ("lib.rs","        let at = gm_layers::gm_layers_edit(&mut self.index, &mut self.keys, id.0, true)", "        return None;","surface","layer_presents_on_the_frame_command_buffer")
    ])+controls(tree,cargo,run,"surface-state",[
        ("surface.rs","        match gm_surface::gm_surface_drawable","        return None;","surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        gm_surface::gm_surface_resize","        return Ok(());","surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        gm_surface::gm_surface_missing","        return true;","surface","unrelated_writes_and_known_missing_drawables_take_no_snapshot")
    ])+controls(tree,cargo,run,"surfaces",[
        ("host.rs","        match Self::reservation(host, false)",'        return Err("skip claim".into());',"lib","another_host_device_is_refused_before_claiming_its_layer"),
        ("window.rs","        match gm_surfaces::gm_surfaces_unseen", "        return None;","lib","a_session_off_the_console_or_asleep_is_named_and_one_that_can_be_seen_is_not"),
        ("surface.rs","        if !gm_surfaces::gm_surfaces_extent",'        return Err("skip extent".into());',"surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        if !gm_surfaces::gm_surfaces_present","        return Ok(());","surface","scaled_present_preserves_layer_drawable_size_and_refuses_oversized"),
        ("surface.rs","        let action=gm_surface::gm_surface_observe","        return Ok(None);","surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        gm_surface::gm_surface_visible","        return false;","surface","layer_presents_on_the_frame_command_buffer")])
