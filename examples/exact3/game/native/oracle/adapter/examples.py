"""Replace portable example routines. Keep cfgs and embedded test bodies."""
from .overlay import replace

def install_examples(root):
    def edit(file,old,new):
        p=root/file
        s=p.read_text()
        assert s.count(old)==1,(file,old)
        p.write_text(s.replace(old,new))
    def body(file,start,end,new):
        p=root/file
        p.write_text(replace(p.read_text(),start,end,new+'\n'))

    scene='atlas/scene.rs'
    body(scene,'fn background()', 'pub fn producers(','''fn page(sheet:bool,red:bool)->Vec<u8>{
    let mut pixels=vec![0;128];
    assert!(gn::gn_atlas(sheet,red,&mut pixels).unwrap());
    pixels
}
fn background()->Vec<u8>{page(false,false)}
fn sheet(red:bool)->Vec<u8>{page(true,red)}
''')
    edit(scene,'w.resource_mut::<Animation>().0 += 1;',"""let tick=&mut w.resource_mut::<Animation>().0;
        *tick=u32::try_from(gn::gn_advance_tick(*tick,cfg!(debug_assertions)).unwrap()).expect("attempt to add with overflow");""")
    edit(scene,'let cell = (tick / 2) % 2;', 'let pose=gn::gn_animation(tick).unwrap();')
    edit(scene,'cell * 4','pose & 255')
    edit(scene,'(tick % 3) as f32','(pose >> 8) as f32')
    preview='atlas/preview.rs'
    body(preview,'    extent: [u32; 2],','\n}', '    state: gn::GnPreview,')
    body(preview,'            extent: [0, 0],','        })','            state: Default::default(),')
    body(preview,'        self.red = !self.red;', '\n    }','''        let red=gn::gn_edit_preview(&mut self.state).unwrap();
        replace_sheet(&mut self.renderer, red);''')
    body(preview,'        if self.extent != pixels {','                let old = self.destination();','''        let plan=gn::gn_resize_preview(&mut self.state,pixels[0],pixels[1],exact_game_render_core::HANDLE_BASE).unwrap();
        if plan!=0 {
            if plan>=2 {''')
    body(preview,'                self.target.index += 1;', '                    return Err("view target handles exhausted', '''                self.target.index=self.state.index;
                if plan==3 {''')
    edit(preview,'            self.extent = pixels;','')
    window='atlas/window.rs'
    body(window,'        let timeout = if visible','        let first = match','''        let timeout=match gn::gn_editor_timeout(visible,check.is_some(),size.pixels[0],size.pixels[1]).unwrap(){
            0=>clock.until_next(),1=>Duration::from_secs(1),_=>Duration::MAX,
        };''')
    body(window,'        let verify = check.is_some()', '        match gpu.show', '''        let verify=gn::gn_verify_edit(check.is_some(),size.pixels!=initial,checked,edits).unwrap();''')
    body(window,'                let ink = if edits', '                    return Err("presented frame', '''                if !gn::gn_ink(&pixels,edits).unwrap(){''')
    body(window,'        if check.is_some() && start.elapsed()', '        if gpu.acquire()', """        let elapsed=start.elapsed();
        match gn::gn_editor_step(check.is_some(),visible,elapsed.as_secs(),elapsed.subsec_nanos(),size.pixels[0],size.pixels[1]).unwrap(){
            0=>continue,
            1=>{},
            _=>return Err(format!("window check stopped after {checked} presented stages")),
        }""")
    edit(window,'if self.stage == 2 {','if gn::gn_editor_resize(self.stage).unwrap() {')
    from fixtures import key_adapter
    (root/'support/wharf_keys.rs').write_text(key_adapter())
    from pathlib import Path
    (root/'support/bundle.rs').write_text(Path('oracle/adapter/bundle.rs').read_text())
    body('wharf-metal.rs','    let (_, manifest) = exact_game_render_core::ShaderKeys::decode', '\n}', '''    let mut dst=[0;160];
    let n=gn::gn_admit_bundle(bundle,pin.unwrap_or_default().as_bytes(),pin.is_some(),&mut dst).unwrap();
    if n==0 {Ok(())}else{Err(String::from_utf8(dst[..n as usize].to_vec()).unwrap())}''')
    launcher(root/'drift.rs', 0, False)
    launcher(root/'lantern-field.rs', 2, False)
    launcher(root/'wharf.rs', 1, False)
    launcher(root/'support/drift_baked.rs', 0, True)
    launcher(root/'support/wharf_baked.rs', 1, True)
    gate(root/'drift-metal.rs',0)
    gate(root/'drift-vulkan.rs',1)
    gate(root/'wharf-metal.rs',2)
    pin=(root/'support/wharf-vulkan.sha256').read_text().rstrip()
    assert len(pin)==64 and ('b"'+pin+'"') in Path('manifest.lsrk').read_text()
    edit('wharf-vulkan.rs','let pin = include_str!("support/wharf-vulkan.sha256").trim_end();',"""let mut raw=[0;64];
        assert!(gn::gn_wharf_vulkan_pin(&mut raw).unwrap());
        let pin=std::str::from_utf8(&raw).unwrap();""")
    gate(root/'wharf-vulkan.rs',3)
    gate(root/'live-atlas.rs',4)

def launcher(path, game, baked):
    from pathlib import Path
    raw=path.read_text()
    prefix=raw[:min(i for i in (raw.find('fn producers('),raw.find('pub fn main('),raw.find('fn main(')) if i>=0)]
    if game==1: prefix=prefix.replace('::{producers, Args', '::{Args')
    code=Path('oracle/adapter/launcher.rs').read_text()
    if baked:
        sig=raw[raw.index('pub fn main('):].split(' {',1)[0]
        code=code.replace('fn main() -> std::process::ExitCode',sig)
        code=code.replace('// HANDLES','let (mut failure, mut bundle_bytes) = (None, None);')
        tasks=Path('oracle/adapter/baked.rs').read_text()
        if game==1:
            code=code.replace('let mut op = 0;', 'let mut admit = Some(admit);\n    let mut op = 0;')
            tasks=tasks.replace('// ADMIT','''3 => {
                reply = match admit.take().unwrap()(bundle_bytes.take().unwrap()) {
                    Ok(bytes) => { bundle_bytes = Some(bytes); 1 }
                    Err(error) => { failure = Some(error); 2 }
                };
            }''')
        code=code.replace('// BUNDLE',tasks)
    else:
        code=code.replace('let mut reply =','let reply =')
    substitutions={
        'GAME_INDEX':str(game),'BAKED':str(baked).lower(),
        'GAME_TYPE':['Drift','WharfGame','LanternField'][game],
        'ARGS':'Args { moths: plan[3] as _, ..Args::default() }' if game==2 else 'Args::default()',
        'DIMENSIONS':'keys::SIZE[0] as u32, keys::SIZE[1] as u32' if game==1 else '0, 0',
        'DRIFT_SEED':'exact_game_drift::SEED' if game==0 else '0',
        'BINDINGS':['exact_game_drift::bindings()','keys::bindings()','bindings()'][game],
        'RUN':('screen::' if baked and game==0 else '')+'run'+('' if baked and game==1 else '::<'+['Drift','WharfGame','LanternField'][game]+'>'),
        '// REGISTER':['1 => renderer.add(exact_game_drift::sprites()),\n            2 => renderer.add(exact_game_drift::meshes()),',
                       '3 => exact_game_wharf::producers(renderer),','1 => renderer.add(sprites()),'][game]
    }
    for key,value in substitutions.items():code=code.replace(key,value)
    path.write_text(prefix+code)

def gate(path,app):
    from pathlib import Path
    raw=path.read_text()
    helper='''
fn gate() -> Option<String> {
    let mut dst = [0; 128];
    let n = gn::gn_gate(APP, cfg!(target_os="macos"), cfg!(target_os="linux"), &mut dst).unwrap();
    (n != 0).then(|| String::from_utf8(dst[..n as usize].to_vec()).unwrap())
}
'''.replace('APP',str(app))
    entry='fn main() -> std::process::ExitCode {'
    if app==4:
        raw=replace(raw,'fn main() -> Result<(), String> {','#[cfg(not(target_os',Path('oracle/adapter/editor.rs').read_text()+'\n')
    else:
        assert raw.count(entry)==2
        raw=raw.replace(entry,entry+'''
    if let Some(message) = gate() {
        eprintln!("{message}");
        return std::process::ExitCode::FAILURE;
    }''',1)
    at=raw.rindex(entry)
    end=raw.index('\n}',at)
    raw=raw[:at]+entry+'''
    eprintln!("{}", gate().expect("screen is unavailable on this platform"));
    std::process::ExitCode::FAILURE'''+raw[end:]
    path.write_text(raw+helper)
