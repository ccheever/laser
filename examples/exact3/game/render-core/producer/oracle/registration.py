"""Install the K registration header after the group-specific method rewrites."""
import re


def one(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)


def install(src):
    path = src/'producer.rs'
    s = one(path.read_text(), 'pub(crate) struct Registered {\n    pub renderer: u64,\n    pub owner: u32,',
            'pub(crate) struct Registered {\n    pub header: k::RcRegistrationState,')
    s = one(s, "    pub time: Option<&'static crate::time::Uniform>,\n", "")
    for field in ('arrival', 'wants_poses', 'report_empty', 'pose_order_y'):
        s = one(s, '    pub '+field+': bool,\n', '')
    path.write_text(s)

    path = src/'renderer.rs'
    s = one(path.read_text(),'write_globals: crate::time::Write,','globals: k::RcUniformState,')
    s = one(s, 'write_globals: |gpu, w, _, _, bytes| gpu.globals(w, bytes),',
            'globals: k::rc_uniform_new().unwrap(),')
    s = one(s, 'renderer: self.identity,\n            owner: owner as u32,',
            'header: k::rc_registration_new(self.identity,owner as u32).unwrap(),')
    s = one(s, '''if let Some(time) = registered.time {
                    (time.shader)(&mut shader.text);
                }''', '''if k::rc_registration_has(registered.header,0).unwrap() {
                    crate::time::splice_time(&mut shader.text);
                }''')
    s = one(s, '''if let Some(time) = registered.time {
            self.write_globals = time.write;
            self.gpu.globals_bytes = crate::gpu::GLOBALS_BYTES + 16;
            #[cfg(all(target_arch = "wasm32", not(exact_baked_shaders)))]
            (time.shader)(&mut shader.text);
        }''', '''self.gpu.globals_bytes=k::rc_uniform_publish(&mut self.globals,
            registered.header,crate::gpu::GLOBALS_BYTES as u32).unwrap() as u64;
        #[cfg(all(target_arch = "wasm32", not(exact_baked_shaders)))]
        if k::rc_registration_has(registered.header,0).unwrap() {
            crate::time::splice_time(&mut shader.text);
        }''')
    path.write_text(s.replace('k::rc_registration','crate::rc_native::rc_registration').replace('k::rc_uniform','crate::rc_native::rc_uniform').replace('k::RcUniformState','crate::rc_native::RcUniformState'))
    path = src/'keyed.rs'
    path.write_text(one(path.read_text(),'registered.time.is_some()',
                        'k::rc_registration_has(registered.header,0).unwrap()'))
    path = src/'frame.rs'
    path.write_text(one(path.read_text(),
        '(self.write_globals)(&mut self.gpu, &mut w, sim.tick(), phase, &globals);',
        '''let mut globals_buf=[0u8;crate::gpu::GLOBALS_BYTES as usize+16];
            let bytes=&mut globals_buf[..self.gpu.globals_bytes as usize];
            assert!(crate::rc_native::rc_displayed_tick(self.globals,sim.tick().0,
                phase.to_bits(),&globals,bytes).unwrap());
            self.gpu.globals(&mut w,bytes);'''))

    for name in ['arrival','renderer','renderer/sync','renderer/world','renderer/pose_map',
                 'producer/registrar','spatial','batch','frame/report','gpu/pipelines']:
        path = src/(name+'.rs')
        s = path.read_text().replace('registered.owner','registered.header.owner').replace(
            'registered.renderer','registered.header.renderer')
        if name=='arrival':
            s=one(s,'r.owner, r.renderer','r.header.owner, r.header.renderer')
        for index, field in enumerate(['arrival','wants_poses','report_empty','pose_order_y'],1):
            s=re.sub(r'\b(r|self\.registered)\.'+field+r' = (true|false);',
                lambda m: f'assert!(crate::rc_native::rc_registration_set(&mut {m[1]}.header,{index},{m[2]}).unwrap());',s)
            if name != 'gpu/pipelines': # That module also calls a Geometry "registered".
                s=re.sub(r'\b((?:s\.|slot\.|s\[p\]\.|slots\[\*p\]\.)?registered)\.'+field+r'\b',
                    lambda m: f'crate::rc_native::rc_registration_has({m[1]}.header,{index}).unwrap()',s)
        path.write_text(s)
    import runpy
    from pathlib import Path
    runpy.run_path(str(Path(__file__).parent/'adapter/declarations.py'))['install'](src)
