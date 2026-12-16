"""Replace selected operations in the scratch package. Retain every test module."""
from pathlib import Path

def adapt(src):
    def patch(name,start,end,body):
        p=src/(name+'.rs')
        s=p.read_text()
        a=s.index(start)
        b=s.index(end,a+len(start))
        p.write_text(s[:a]+body+s[b:])
    def body(name,fn,replacement):
        p=src/(name+'.rs')
        s=p.read_text()
        a=s.index('{',s.index('fn '+fn+'('))+1
        if fn=='build_with': a=s.index('{',a)+1
        b=s.index('\n}',a)
        p.write_text(s[:a]+'\n'+replacement+s[b:])
    main=src/'main.rs'
    s=main.read_text().replace('match args.as_slice() {','''let command_id = exact_android_tool::ffi::at_command(
        args.first().map(|v|v.as_encoded_bytes()).unwrap_or_default(),
        args.len().try_into().unwrap()).unwrap();
    match args.as_slice() {''')
    for index,verb in enumerate('preflight game build gen-world-table gen-launch-exls bake-vectors stage-native-views verify-hybrid'.split(),1):
        s=s.replace(f'if command == "{verb}"',f'if command_id == {index}')
    main.write_text(s.replace('[command,','[_command,').replace('[command]','[_command]'))
    patch('tool','pub fn preflight()', 'pub use build::build;', '')
    patch('tool','impl Sizes {','include!("android.rs");',Path("oracle/adapter/tool.rs").read_text())
    patch('ledger','        let ledger: Self =', '        Ok(ledger)', '''        let mut text=vec![0;input.len()];
        let (mut m,mut c)=([0;21],[0;21]);
        let status=crate::ffi::at_read_ledger(input.as_bytes(),&mut text,&mut m,&mut c).unwrap();
        if status==0xfffffffe {
            // Rust's syntax/type diagnostic includes a source excerpt and spans.
            return Err(match toml::from_str::<Self>(input) {
                Err(error)=>format!("read android/ledger.toml: {error}"),
                Ok(_)=>"K refused a ledger accepted by Rust".into(),
            })
        }
        let sizes=|data:&[u64]| Sizes {apk:data[0],library:data[1],dex:data[2],resources:data[3],plan:data[4],signature:data[5],zip_overhead:data[6]};
        let row=|i:usize|LedgerRow{measured:sizes(&m[i..]),ceiling:sizes(&c[i..])};
        let ledger=Self{hello:row(0),hello_delivery:row(7),reference:row(14)};
        let rows=[("hello",&ledger.hello),("hello_delivery",&ledger.hello_delivery),("reference",&ledger.reference)];
        if status!=0 {
            let (name,row)=rows[(status>>16) as usize];
            let part=((status>>8)&255) as usize;
            if part!=0 {
                let (part,limit)=row.ceiling.parts()[part-1];
                return Err(format!("android/ledger.toml {name}.{part} ceiling {limit} B must be a multiple of 4096 B"))
            }
            row.measured.check(row.ceiling)?;
        }
''')
    patch('sdk','    let mut readable = |name|','\n}\n', '''    let mut request=crate::ffi::at_rust_src(0,true).unwrap();
    loop {
        let ok=match request {
            0=>return Ok(()),
            1=>library.join("Cargo.lock").is_file(),
            2=>open(&library.join("Cargo.lock")).is_ok(),
            3=>library.join("std/Cargo.toml").is_file(),
            4=>open(&library.join("std/Cargo.toml")).is_ok(),
            5=>return Err(format!("rust-src is missing for {channel}; run rustup component add rust-src --toolchain {channel}")),
            _=>unreachable!()
        };
        request=crate::ffi::at_rust_src(request,ok).unwrap();
    }''')
    (src/'delivery_fixture.rs').write_text(Path('oracle/adapter/fixture.rs').read_text())
    body('delivery','inputs','''    let path=app_dir.join("delivery.json");
    let step=|request,ok| crate::ffi::at_delivery(matches!(product,Product::Hello),request,ok).unwrap();
    let mut request=step(0,true);
    let mut raw=None;
    let mut parsed=None;
    let mut encoded=None;
    loop {
        request=match request {
            0=>return Ok(None),
            1=>step(1,path.is_file()),
            2=>{ raw=Some(std::fs::read(&path));step(2,raw.as_ref().unwrap().is_ok()) },
            3=>{ parsed=Some(exact_delivery::DeliveryBootstrap::parse_and_validate(raw.as_ref().unwrap().as_ref().unwrap()));step(3,parsed.as_ref().unwrap().is_ok()) },
            4=>{ encoded=Some(serde_json::to_vec(&parsed.as_ref().unwrap().as_ref().unwrap().0));step(4,encoded.as_ref().unwrap().is_ok()) },
            5=>return Ok(Some(Delivery{java:workspace.join(JAVA),bootstrap:encoded.unwrap().unwrap()})),
            6=>return Err(format!("read {}: {}; supply a readable delivery.json",path.display(),raw.unwrap().err().unwrap())),
            7=>return Err(format!("invalid {}: {}; fix the signed root or delivery.json fields",path.display(),parsed.unwrap().err().unwrap())),
            8=>return Err(format!("serialize {}: {}",path.display(),encoded.unwrap().err().unwrap())),
            _=>unreachable!()
        };
    }''')
    body('build','hello_link_args','''    let mut dst=[0;512];
    let n=crate::ffi::at_link_args(&mut dst).unwrap();
    dst[..n as usize].split(|&x|x==0).map(|b|String::from_utf8(b.to_vec()).unwrap()).collect()''')
    body('build','output_directory','''    let path=directory.as_os_str().as_encoded_bytes();
    if crate::ffi::at_output(path,false,false,false).unwrap()==1{
        return Err(format!("unsupported option {:?} in the APK build directory position; use a directory path",directory))
    }
    let resolved=resolve(directory,"resolve APK build directory")?;
    if crate::ffi::at_output(path,true,resolved.starts_with(workspace),resolved.starts_with(workspace.join("target"))).unwrap()==3 {
        return Err(format!("APK build directory {} is inside the checkout; use target/ or a directory outside the checkout",resolved.display()))
    }
    Ok(resolved)''')
    (src/'activity.rs').write_text(Path('oracle/adapter/activity.rs').read_text())
    body('native_views','bound','    crate::ffi::at_bound(max.unwrap_or_default(),max.is_some()).unwrap()')
    body('native_views','release_class','''    let mut dst=[0;83];
    assert!(crate::ffi::at_digest(release,resources.unwrap_or_default(),true,&mut dst).unwrap());
    String::from_utf8(dst.to_vec()).unwrap()''')
    body('native_views/resources','digest','''    let mut dst=[0;64];
    assert!(crate::ffi::at_digest(bytes,&[],false,&mut dst).unwrap());
    String::from_utf8(dst.to_vec()).unwrap()''')
    patch('native_views/resources','        if item.name != "resources.arsc"','            return Err(format!("unsupported Android APK resource', '''        if !crate::ffi::at_resource(item.name.as_bytes()).unwrap() {
''')
    body('native_views/protocol','literal','''    let mut dst=vec![0;6*s.len()+2];
    let n=crate::ffi::at_literal(s.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(dst).unwrap())''')
    patch('native_views/libraries','        if let Some(first) = self.pins.get','                return Err(format!(', '''        let old=self.pins.get(&pin.module);
        let first=old.unwrap_or(&pin);
        let code=crate::ffi::at_merge_pin(old.is_some(),first.version.as_bytes(),first.digest.as_bytes(),pin.version.as_bytes(),pin.digest.as_bytes()).unwrap();
        if code!=1 {
            if code==2 {
''')
    (src/'native_views/gradle.rs').write_text(Path('oracle/adapter/gradle.rs').read_text())
    body('verify','badging','''    let status=crate::product_badge(output,product as u32);
    if status==0{return Ok(())}
    let package=product.package();
    let activity=format!("{package}.MainActivity");
    launch_error(status,package,MIN_SDK,TARGET_SDK,&activity)''')
    p=src/'verify.rs'
    v=p.read_text()
    # Replace the SDK driver, remove obsolete ZIP readers and export table.
    v=v[:v.index('pub(crate) fn verify(')]+v[v.index('pub(crate) fn native_extraction('):]
    v=v[:v.index('fn word(')]+v[v.index('pub(crate) fn no_driver('):]
    v=v[:v.index('const DELIVERY_EXPORTS')]+v[v.index('pub(crate) fn exports('):]
    v=v[:v.index('pub(crate) fn verify_apk(')]+Path('oracle/adapter/inspect.rs').read_text()+'\n'+v[v.index('fn elf_result('):]
    p.write_text(v)
    p=src/'hybrid_verify.rs'
    markers=p.read_text().split('for needle in [',1)[1].split('] {',1)[0]
    body('hybrid_verify','no_wgsl_payload','''    let code=crate::shader_marker(bytes);
    if code==0 {return Ok(())}
    let markers=['''+markers+'''];
    let text=String::from_utf8_lossy(markers[(code-1)as usize]);
    Err(format!("{SURFACE_LIB} contains raw WGSL marker `{text}`; build with --cfg exact_baked_shaders"))''')
    with (src/'tool.rs').open('a') as f:
        f.write(Path('oracle/adapter/module.rs').read_text())
        f.write(Path('oracle/adapter/policy.rs').read_text())
    for name in ['native_views','activity','hybrid_verify']:
        p=src/(name+'.rs')
        text=p.read_text()
        for call in ['native_views','vectors']:
            for plan in ['plan','&decoded_plan']:
                text=text.replace('exact_core_link::plan_uses_'+call+'('+plan+')',
                                  'crate::ffi::cl_plan_uses_'+call+'(&crate::at_node_kinds('+plan+')).unwrap()')
        text=text.replace('exact_module_schema::android::assemble_android_manifest(', 'crate::at_manifest(')
        text=text.replace('assemble_android_manifest(&base, modules)','crate::at_manifest(&base, modules)')
        p.write_text(text)
    patch('hybrid_verify','    // Stage 1: pre-strip symbol audit on private unstripped .so copies.','    // Stage 2: staged signed APK ZIP/ELF/DEX/shader/manifest/signature verification.',Path('oracle/adapter/hybrid_stage1.rs').read_text())
    # verify_hybrid_with's body is K: Stage 1 (at_hybrid_stage1), the
    # entry walk (at_hybrid_walk), every later check (at_hybrid_after) and
    # the zip overhead (at_hybrid_overhead).
    patch('hybrid_verify','    // Stage 2: staged signed APK ZIP/ELF/DEX/shader/manifest/signature verification.',
          '    let mut dex_classes = HashSet::new();',Path('oracle/adapter/hybrid_walk.rs').read_text())
    patch('hybrid_verify','    let mut dex_classes = HashSet::new();','    let accounted = sizes.android_library',Path('oracle/adapter/hybrid_after.rs').read_text())
    patch('hybrid_verify','    let accounted = sizes.android_library','    Ok(sizes)',
          '''    match crate::ffi::at_hybrid_overhead(&mut state, &mut text).unwrap() {
        0 => sizes.zip_overhead = state[14],
        1 => return Err(said(&text, &state)),
        _ => panic!("at_hybrid_overhead refused the adapter's buffers"),
    }
''')
    # LiveTools runs the SDK tools; K picks the bake_shaders package.
    patch('hybrid_verify','        if let Some(spec) = BUILT_IN_WORLDS','            let assets_path = match assets {','''        let mut package = [0u8; 23];
        let n = crate::ffi::at_hybrid_bake(world.as_bytes(), &mut package).unwrap();
        assert!(n >= 0, "at_hybrid_bake refused the adapter's buffer");
        if n > 0 {
            let pkg = std::str::from_utf8(&package[..n as usize]).unwrap();
''')
    # Rust with no caller once verify_hybrid_with's body is K.
    p=src/'hybrid_verify.rs'
    v=p.read_text()
    for name in ['parse_nm_symbol_line','no_surface_driver_symbols','valid_bundled_asset_rel']:
        a=v.rindex('\n',0,v.index('fn '+name+'('))+1
        v=v[:a]+v[v.index('\n}\n',a)+3:]
    p.write_text(v)
    body('world_table','parse_worlds_value','    at_read_worlds(&value.to_string(),Path::new("app.json"))')
    patch('world_table','    let value: serde_json::Value =','\n}', '    at_read_worlds(&text,&app_json)')
    with (src/'world_table.rs').open('a') as f:
        f.write(Path('oracle/adapter/worlds.rs').read_text())
    body('build','build_with',Path('oracle/adapter/build.rs').read_text())
    patch('sdk','                release\n                    .lines()', '\n            })','''                crate::jdk_release(&release)''')
    patch('sdk','            name.as_encoded_bytes().starts_with', '                && file.path()', '''            crate::std_name(&name)
''')
    patch('main','match product.to_str() {','                _ => return Err', '''match exact_android_tool::ffi::at_product(product.as_encoded_bytes()).unwrap() {
                0 => Product::Hello,
                1 => Product::Reference,
''')
    patch('tool','impl Product {','#[derive(Clone, Copy, Debug, Default', '''impl Product {
    fn text(self,apk:bool)->&'static str {
        static TEXT:[std::sync::OnceLock<String>;4]=[const {std::sync::OnceLock::new()};4];
        TEXT[self as usize*2+apk as usize].get_or_init(||{
            let mut dst=[0;64];
            let n=ffi::at_product_text(self as u32,apk,&mut dst).unwrap();
            String::from_utf8(dst[..n as usize].to_owned()).unwrap()
        })
    }
    pub fn package(self)->&'static str {self.text(false)}
    pub fn apk_name(self)->&'static str {self.text(true)}
}

''')
