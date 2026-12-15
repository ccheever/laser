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
    p=root/"surface.rs"
    replace(p,"self.visible && self.config.width.min(self.config.height) != 0",
            "gm_surfaces::gm_surfaces_visible(self.visible,self.config.width,self.config.height).unwrap()")
    replace(p,"if (!hosted && width.min(height) == 0) || width.max(height) > self.max_dimension {",
            "if !gm_surfaces::gm_surfaces_extent(width,height,self.max_dimension,hosted).unwrap() {")
    section(p,"        let converted = desc.format", '            return Err(\n                "present texture differs',
            """        if !gm_surfaces::gm_surfaces_present(desc.size.width,desc.size.height,
            layer.config.width,layer.config.height,desc.format as u32,layer.config.format as u32,
            layer.layer.hosted(),self.conversion.is_some()).unwrap() {""")
    section(p,"        if layer != self.layer.pointer()", "                if let pacing::Paced::Link(pacer)",
            """        let same=layer==self.layer.pointer();
        let (width,height)=if same {(texture.width(),texture.height())}else{(0,0)};
        let mut misses=[u32::from(self.mismatches)];
        let action=gm_surfaces::gm_surfaces_acquire(same,any_extent,self.layer.hosted(),
            width as u64,height as u64,self.config.width,self.config.height,&mut misses).unwrap();
        self.mismatches=misses[0] as u8;
        if action!=3 {
            if action!=0 {""")
    section(p,"                self.mismatches = self.mismatches.saturating_add(1);",
            "                    self.submitted();","                if action==2 {")
    replace(p,"        self.mismatches = 0;\n        if texture.pixelFormat()", "        if texture.pixelFormat()")
    p.write_text(p.read_text()+binding("surfaces"))


def bypass(tree,cargo,run):
    return controls(tree,cargo,run,"layers",[
        ("lib.rs","        gm_layers::gm_layers_find", "        return usize::MAX;","surface","layer_presents_on_the_frame_command_buffer"),
        ("lib.rs","        let capacity = gm_layers::gm_layers_capacity", "        return None;","surface","layer_presents_on_the_frame_command_buffer"),
        ("lib.rs","        let at = gm_layers::gm_layers_edit(&mut self.index, &mut self.keys, id.0, true)", "        return None;","surface","layer_presents_on_the_frame_command_buffer")
    ])+controls(tree,cargo,run,"surfaces",[
        ("host.rs","        match Self::reservation(host, false)",'        return Err("skip claim".into());',"lib","another_host_device_is_refused_before_claiming_its_layer"),
        ("window.rs","        match gm_surfaces::gm_surfaces_unseen", "        return None;","lib","a_session_off_the_console_or_asleep_is_named_and_one_that_can_be_seen_is_not"),
        ("surface.rs","        if !gm_surfaces::gm_surfaces_extent",'        return Err("skip extent".into());',"surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        if !gm_surfaces::gm_surfaces_present","        return Ok(());","surface","scaled_present_preserves_layer_drawable_size_and_refuses_oversized"),
        ("surface.rs","        let action=gm_surfaces::gm_surfaces_acquire","        return Ok(None);","surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        gm_surfaces::gm_surfaces_visible","        return false;","surface","layer_presents_on_the_frame_command_buffer")])
