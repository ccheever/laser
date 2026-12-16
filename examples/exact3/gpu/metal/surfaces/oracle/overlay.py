from pathlib import Path
from overlay_tools import binding, replace, section, controls


def overlay(tree):
    root=tree/"metal/src"
    device=root/"lib.rs"
    replace(device,"layers: BTreeMap<SurfaceId, MetalSurface>,","layers: Layers,")
    replace(device,"layers: BTreeMap::new(),","layers: Layers::default(),")
    device.write_text(device.read_text()+binding("layers")+Path("shared/adapter/layers.rs").read_text())
    section(root/"host.rs","thread_local! {","impl MetalDevice {",
            binding("surfaces")+binding("surface_slots")+binding("surface_actions")+Path("surfaces/oracle/adapter/host.rs").read_text())
    section(root/"window.rs", "    pub fn unseen(self)", "impl MetalDevice {", """
    pub fn unseen(self) -> Option<&'static str> {
        let session=gm_surface_slots::GmSession{present:self.present as u32,on_console:self.on_console as u32,asleep:self.asleep as u32};
        match gm_surface_slots::gm_surfaces_session(session).unwrap() {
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
            """let layer=gm_surface_slots::GmLayer {
            layer:self.layer.pointer().as_ptr() as u64,hosted:self.layer.hosted() as u32,..Default::default()
        };
        if !gm_surface_slots::gm_surfaces_release_view(&layer,MainThreadMarker::new().is_some()).unwrap() {""")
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

    def adapter(name):
        return Path("surfaces/oracle/adapter",name+".rs").read_text()
    section(host,"        let (device, adapter) =", "    /// Set the drawable extent",adapter("new"))
    w=root/"window.rs"
    section(w,"                let host = HostLayer::new", "            }\n            other =>",adapter("install"))
    section(w,"    pub fn attach_window(", "    /// Makes the conversion",adapter("window"))
    replace(w,"self.host.layer.pointer() == other.host.layer.pointer()",
            "gm_surfaces::gm_surfaces_same(self.host.layer.pointer().as_ptr() as u64, other.host.layer.pointer().as_ptr() as u64).unwrap()")
    section(w,"            matches!(\n                s.source,", "        })", """
            let (tag,supplied)=s.drawable_loan();
            gm_surfaces::gm_surfaces_holds(tag,supplied.is_some()).unwrap()""")
    section(w,"pub(super) struct WindowSize(", "/// What a process may read",adapter("layout"))
    w.write_text(w.read_text()+binding("callbacks")+binding("surface_slots"))
    replace(p,"    fn drawable_loan(","    pub(super) fn drawable_loan(")
    section(p,"        if self.layers.contains_key", "        self.layers.insert(",adapter("attach"))
    section(p,"        let hosted_extent =", "    /// Attaches a session-owned",adapter("resize"))
    section(p,"    pub(super) fn settle(", "    pub(super) fn format(",adapter("stop"))
    section(p,"        let free = match &self.pacing", "struct DrawableSettings",adapter("drop"))
    section(p,"    ffi::native(operation, apply)", "pub(super) fn size_view_layer",adapter("change"))
    section(p,"        if texture.pixelFormat()", "    pub(super) fn present(",adapter("texture"))
    section(p,"        let next_gen =", "    pub fn read(&self)",adapter("snapshot"))
    replace(p,"self.enabled.load(Ordering::Acquire) && self.offscreen_probe.load(Ordering::Acquire)",
            "gm_surfaces::gm_surfaces_probe(self.enabled.load(Ordering::Acquire),self.offscreen_probe.load(Ordering::Acquire)).unwrap()")
    replace(p,"        if pixels.contains(&0) {".lstrip(),"if gm_surfaces::gm_surfaces_size(pixels[0],pixels[1],true).unwrap()==0 {")
    replace(p,"if !matches!(s.pacing, pacing::Paced::Off(_)) {","if !gm_surfaces::gm_surfaces_supply(s.pacing_tag()).unwrap() {")
    replace(p,"self.source = match self.pacing {\n            pacing::Paced::Link(_) =>","self.source = match gm_surfaces::gm_surface_submitted(self.pacing_tag()).unwrap() {\n            1 =>")
    section(p,"        if !self.first_picture_presented() {","        cmd.presentDrawable",adapter("record"))
    section(p,"                    return Err(format!(", "                }\n            }\n            return Ok(None);", """
                    return Err(diagnostic(|out|gm_surface_actions::gm_surfaces_mismatch(
                        width as u64,height as u64,self.state.width,self.state.height,out).unwrap()));""")
    p.write_text(p.read_text()+binding("surface_actions"))
    section(p,"        let desc = created","        // An RGBA8",adapter("resolve"))
    section(p,"        self.offscreen_probe","    pub fn is_enabled", """
        let mut sink=gm_surface_slots::GmSnapshotSink::default();
        let probe=gm_surface_slots::gm_surfaces_enable(&mut sink,offscreen_probe).unwrap();
        self.offscreen_probe.store(probe!=0,Ordering::Release);
        self.enabled.store(sink.enabled!=0,Ordering::Release);
    }""")
    section(p,"        let tag = match &held", "            0 => None,", """
        let slot=gm_surface_slots::GmExecutorSlot {pending:held.is_some() as u32, ..Default::default()};
        let update=gm_surface_slots::GmPending {
            drawable:held.as_ref().is_some_and(Option::is_some) as u64,..Default::default()
        };
        let (source,drawable)=self.drawable_loan();
        let free=held.is_none() && source==0 && self.pacing.layer_free();
        match gm_surface_slots::gm_surfaces_pick(slot,&update,source,drawable.is_some(),free).unwrap() {""")
    p.write_text(p.read_text()+binding("surface_slots"))
    p.write_text(p.read_text()+adapter("drive"))

    for path in [p,w]:
        path.write_text(path.read_text()+binding("view"))
    section(p,"struct DrawableSettings {","impl DrawableSettings {","""struct DrawableSettings {
    row:gm_surface_actions::GmSurfacesSettings,
    colorspace:Option<Retained<CGColorSpace>>,
}""")
    section(p,"        Ok(Self {\n            format: pixel_format(format),","    // Main owns these settings","""
        let mut row=gm_surface_actions::GmSurfacesSettings::default();
        gm_surface_actions::gm_surfaces_settings(&mut row,pixel_format(format).0 as u64,false,timeout,false).unwrap();
        Ok(Self{row,colorspace})
    }
    fn read(layer:&CAMetalLayer)->Self {
        let format=layer.pixelFormat();
        let colorspace=layer.colorspace();
        let mut row=gm_surface_actions::GmSurfacesSettings::default();
        gm_surface_actions::gm_surfaces_settings(&mut row,format.0 as u64,layer.framebufferOnly(),layer.allowsNextDrawableTimeout(),true).unwrap();
        Self{row,colorspace}
    }""")
    section(p,"    fn apply(&self, layer:", "pub(super) fn configure_view_layer",adapter("view"))
    section(p,"    pub(super) fn check_size(","    /// After a frame",adapter("size"))
    section(p,"                if let pacing::Paced::Link(pacer) = &self.pacing {","                if action==2",adapter("return"))
    section(host,"            return Err(format!(","        }\n        self.attach_layer(", """
            let words=[host.adapter.backend,host.adapter.vendor,host.adapter.device,
                self.adapter.backend,self.adapter.vendor,self.adapter.device];
            return Err(surface::diagnostic(|out|gm_surface_actions::gm_surfaces_wrong_device(&words,out).unwrap()));""")
    section(host,"            MetalSurfaceConfig {","            visible,", "            surface::view_config(pixels).0,")
    replace(p,"let settings = DrawableSettings::new(WINDOW_FORMAT, true, true)?;", """let (config,count_new)=view_config([0,0]);
    let settings=DrawableSettings::new(config.format,gm_view::gm_surfaces_srgb(true,config.format as u32).unwrap(),config.allows_next_drawable_timeout)?;""")
    replace(p,"config.format == Format::Bgra8UnormSrgb,","gm_view::gm_surfaces_srgb(false,config.format as u32).unwrap(),")
    section(p,"            || {\n                // Main sets","        )\n    });","""            || settings.apply(layer,true,false,Some(device),None,count_new),
            || before.apply(layer,true,true,previous_device.as_deref(),None,count),""")
    section(p,'        "attach layer",',"    )\n}",'''        "attach layer",
        || settings.apply(layer,false,false,Some(device),Some(CGSize::new(config.width.into(), config.height.into())),0),
        || before.apply(layer,false,true,previous.as_deref(),Some(extent),0),''')
    replace(p,"if before == size {","if gm_view::gm_surfaces_equal(before.width,before.height,size.width,size.height).unwrap() {")
    replace(p,"if let Some(raw) = self.layer.raw()\n            && !self.state.timeout\n        {",
            """if gm_view::gm_surfaces_enable_timeout(self.layer.raw().is_some(),self.state.timeout).unwrap() {
            let raw=self.layer.raw().unwrap();""")
    w.write_text(w.read_text()+binding("surface_actions"))
    replace(w,"    installed: bool,", "    owner: gm_surface_actions::GmSurfacesWindow,")
    replace(w,"let installed = !layer.pre_existing();","""let mut owner=gm_surface_actions::GmSurfacesWindow::default();
                let installed=gm_surface_actions::gm_surfaces_install(&mut owner,layer.pre_existing()).unwrap();""")
    section(w,"        if self.installed {","/// A game's requested","""
        let main=objc2::MainThreadMarker::new();
        let action=gm_surface_actions::gm_surfaces_remove_view(&mut self.owner,main.is_some()).unwrap();
        if action==0 {return}
        let layer=self.host.layer.clone();
        let remove=move |main| {
            let _=ffi::native("remove the window's layer",||ffi::remove_from_view(layer.on_main(main)));
        };
        match action {
            1=>remove(main.unwrap()),
            2=>ffi::on_main(remove),
            _=>unreachable!(),
        }
    }
}
""")
    replace(w,"if self.conversion.is_none() {","if gm_surface_actions::gm_surfaces_conversion(self.conversion.is_some()).unwrap() {")
    section(w,"        let handle = window.window_handle()", "        match handle.as_raw()", """
        let handle=window.window_handle().map_err(|e|surface::parts(&e.to_string(),"",
            |i,out|gm_surface_actions::gm_surfaces_window_error(true,i,out)))?;""")
    section(w,"            other => Err(format!(", "        }\n    }", """
            other=>Err(surface::parts(&format!("{other:?}"),"",
                |i,out|gm_surface_actions::gm_surfaces_window_error(false,i,out))),""")


def bypass(tree,cargo,run):
    return controls(tree,cargo,run,"layers",[
        ("lib.rs","        gm_layers::gm_layers_find", "        return usize::MAX;","surface","layer_presents_on_the_frame_command_buffer"),
        ("lib.rs","        let capacity = gm_layers::gm_layers_capacity", "        return None;","surface","layer_presents_on_the_frame_command_buffer"),
        ("lib.rs","        let at = gm_layers::gm_layers_edit(&mut self.index, &mut self.keys, id.0, true)", "        return None;","surface","layer_presents_on_the_frame_command_buffer")
    ])+controls(tree,cargo,run,"surface-state",[
        ("surface.rs","        match gm_surface_slots::gm_surfaces_pick","        return None;","surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        let hosted=s.layer.hosted();","        return Ok(());","surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        gm_surface::gm_surface_missing","        return true;","surface","unrelated_writes_and_known_missing_drawables_take_no_snapshot")
    ])+controls(tree,cargo,run,"surfaces",[
        ("host.rs","        match Self::reservation(&mut owner,host,false)",'        return Err("skip claim".into());',"lib","another_host_device_is_refused_before_claiming_its_layer"),
        ("window.rs","        match gm_surface_slots::gm_surfaces_session", "        return None;","lib","a_session_off_the_console_or_asleep_is_named_and_one_that_can_be_seen_is_not"),
        ("surface.rs","        if !gm_surfaces::gm_surfaces_extent",'        return Err("skip extent".into());',"surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        if !gm_surfaces::gm_surfaces_present","        return Ok(());","surface","scaled_present_preserves_layer_drawable_size_and_refuses_oversized"),
        ("surface.rs","        let action=gm_surface::gm_surface_observe","        return Ok(None);","surface","layer_presents_on_the_frame_command_buffer"),
        ("surface.rs","        gm_surface::gm_surface_visible","        return false;","surface","layer_presents_on_the_frame_command_buffer")])


def wrong_answers(tree,cargo,run):
    """Execute K normally, then replace the selected answer at its consumer."""
    refused=[]
    for file,call,wrong,target,name in [
        ("surface.rs","gm_surfaces_texture(Kind::Texture as u32,texture.index,staged.is_some(),&object)","0u32","surface","layer_presents_on_the_frame_command_buffer"),
        ("window.rs","gm_surfaces_session(session)","0u32","lib","a_session_off_the_console_or_asleep_is_named_and_one_that_can_be_seen_is_not"),
        ("host.rs","gm_surfaces_reservation(owner,&mut state,host,main,release)","1u32","lib","another_host_device_is_refused_before_claiming_its_layer"),
    ]:
        p=tree/"metal/src"/file
        original=p.read_text()
        try:
            replace(p,call+".unwrap()",call+".map(|_|"+wrong+").unwrap()")
            args=["--lib"] if target=="lib" else ["--test",target]
            log=run(cargo(tree,*args,name),file+"-answer.log",expected_failure=True)
            assert name+" ... FAILED" in log and "test result: FAILED" in log
            refused.append(dict(file=file,call=call.split("(")[0],refused=name))
        finally:
            p.write_text(original)
    return refused
