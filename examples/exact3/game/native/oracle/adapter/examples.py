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
    edit(scene,'let cell = (tick / 2) % 2;', 'let pose=gn::gn_animation(tick).unwrap();')
    edit(scene,'cell * 4','pose & 255')
    edit(scene,'(tick % 3) as f32','(pose >> 8) as f32')
    preview='atlas/preview.rs'
    edit(preview,'''        if self.extent != pixels {
            if self.extent != [0, 0] {''','''        let mut index=[self.target.index];
        let plan=gn::gn_preview(self.extent[0],self.extent[1],pixels[0],pixels[1],
            exact_game_render_core::HANDLE_BASE,&mut index).unwrap();
        if plan!=0 {
            if plan>=2 {''')
    edit(preview,'''self.target.index += 1;
                if self.target.index >= exact_game_render_core::HANDLE_BASE {''','''self.target.index=index[0];
                if plan==3 {''')
    window='atlas/window.rs'
    body(window,'        let timeout = if visible','        let first = match','''        let timeout=match gn::gn_editor_timeout(visible,check.is_some(),size.pixels[0],size.pixels[1]).unwrap(){
            0=>clock.until_next(),1=>Duration::from_secs(1),_=>Duration::MAX,
        };''')
    body(window,'        let verify = check.is_some()', '        match gpu.show', '''        let verify=gn::gn_verify_edit(check.is_some(),size.pixels!=initial,checked,edits).unwrap();''')
    body(window,'                let ink = if edits', '                    return Err("presented frame', '''                if !gn::gn_ink(&pixels,edits).unwrap(){''')
    edit('live-atlas.rs','a == "--check-window"','gn::gn_window_flag(a.as_bytes()).unwrap()')
    body('support/wharf_keys.rs','    for (action, key) in [','        let bound =','''    for i in 0.. {
        let binding=gn::gn_wharf_key(i).unwrap();
        if binding==0 {break}
        let action=["","left","right","drop"][(binding&255)as usize];
        let key=["","ArrowLeft","KeyA","ArrowRight","KeyD","Space","ArrowDown","KeyS"][(binding>>8)as usize];''')
    body('support/bundle.rs','    match std::fs::read(path)', '\n}', '''    let result=std::fs::read(path);
    let missing=result.as_ref().err().is_some_and(|e|e.kind()==std::io::ErrorKind::NotFound);
    match gn::gn_bundle(1,result.is_ok(),missing,false).unwrap(){
        2=>Ok(Some(result.unwrap())),
        3=>Ok(None),
        5=>Err(format!("the shader bundle {} is there and was not read: {}; fix: make it a file this user can read, or remove it",path.display(),result.unwrap_err())),
        _=>unreachable!()
    }''')
    body('support/bundle.rs','    let exe = std::env::current_exe()', '\n}', '''    let exe=std::env::current_exe();
    match gn::gn_bundle(0,exe.is_ok(),false,false).unwrap(){
        1=>read(&exe.unwrap().with_file_name(name)),
        4=>Err(format!("this executable's path, which {name} is beside, was not read: {}",exe.unwrap_err())),
        _=>unreachable!()
    }''')
    body('wharf-metal.rs','    let pin = pin.ok_or(', '\n}', '''    match gn::gn_wharf_pin(manifest,pin.unwrap_or_default().as_bytes(),pin.is_some()).unwrap(){
        0=>Ok(()),
        1=>Err("Wharf has no Metal manifest pin; fix: build with EXACT_WHARF_METAL_MANIFEST_SHA256 from the validated Wharf bake".into()),
        2=>Err("Metal manifest differs from this build's pin; fix: supply the manifest from Wharf's validated shader bake".into()),
        _=>unreachable!()
    }''')
    for name,game in [('drift.rs',0),('support/drift_baked.rs',0),('wharf.rs',1),('support/wharf_baked.rs',1),('lantern-field.rs',2)]:
        drift='exact_game_drift::SEED' if game==0 else '0'
        dims='keys::SIZE[0] as u32,keys::SIZE[1] as u32' if game==1 else '0,0'
        first='let args = Args {' if game==2 else 'let start = Start::new'
        edit(name,first,f'''let mut plan=[0;4];
    assert!(gn::gn_example({game},{drift},{dims},&mut plan).unwrap());
    {first}''')
        edit(name,['.seed(exact_game_drift::SEED)','.seed(1)','.seed(0x1a17_3f13)'][game],'.seed(plan[0])')
        edit(name,['size: [544.0, 544.0]','size: keys::SIZE','let size = [960.0, 640.0]'][game],
             ('let size = ' if game==2 else 'size: ')+'[plan[1] as f32,plan[2] as f32]')
        if game==2: edit(name,'moths: 200','moths: plan[3] as _')
    for example in ('drift-metal','drift-vulkan','wharf-vulkan','wharf-metal'):
        metal=str(example.endswith('metal')).lower()
        start='fn main() -> std::process::ExitCode {'
        path=root/(example+'.rs')
        s=path.read_text()
        i=s.index(start)+len(start)
        path.write_text(s[:i]+f'''
    if !gn::gn_example_platform({metal},cfg!(target_os="macos"),cfg!(target_os="linux")).unwrap() {{
        return std::process::ExitCode::FAILURE;
    }}'''+s[i:])
