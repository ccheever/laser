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
    patch('tool','        let failures: Vec<_>', '            .map(|((name, actual)', '''        let mask=crate::ffi::at_check_sizes(&self.parts().map(|p|p.1),&ceiling.parts().map(|p|p.1)).unwrap();
        let failures:Vec<_>=self.parts().into_iter().zip(ceiling.parts()).enumerate()
            .filter(|(i,_)|mask&(1<<i)!=0).map(|(_,p)|p)
''')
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
    body('delivery_fixture','hex','''    let mut dst=vec![0;bytes.len()*2];
    assert!(crate::ffi::at_hex(bytes,&mut dst).unwrap());
    String::from_utf8(dst).unwrap()''')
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
    patch('activity','    let package = product.package();','    assemble_android_manifest', '''    let base=activity_text(product,0);
''')
    patch('activity','    let package = product.package();','    io(', '''    let manifest=manifest(product,modules)?;
    let label=activity_text(product,2);
    let activity=activity_text(product,1);
    let label=label.as_str();
''')
    with (src/'activity.rs').open('a') as f:
        f.write('''fn activity_text(product:Product,part:u32)->String {
    let mut dst=[0;1024];
    let n=crate::ffi::at_activity(product as u32,part,&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_owned()).unwrap()
}
''')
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
    patch('native_views/gradle','    for required in [','    let init =', '''    let step=|r,ok|crate::ffi::at_gradle(r,ok).unwrap();
    let mut req=step(0,true);
    loop {
        let names=["","gradle.lockfile","gradle/verification-metadata.xml","build.gradle","build.gradle.kts"];
        req=match req {
            1..=4=>step(req,root.join(names[req as usize]).is_file()),
            5=>break,
            11|12=>return Err(format!("android/SDK needs {}. Run Gradle with --write-locks --write-verification-metadata sha256.",names[(req-10)as usize])),
            14=>return Err("android/SDK needs a Gradle library build".into()),
            _=>unreachable!(),
        };
    }
''')
    patch('native_views/gradle','    fs::write(&init, EXPORT)','    let output =', '''    let write=fs::write(&init,EXPORT);
    req=step(req,write.is_ok());
    if req==15{return Err(write.unwrap_err().to_string())}
''')
    patch('native_views/gradle','    if !output.status.success() {','        return Err(format!(','''    req=step(req,output.status.success());
    if req==16 {
''')
    patch('native_views/gradle','    if !scratch.join("graph.json").is_file() {','        return Err(','''    if step(req,scratch.join("graph.json").is_file())==17 {
''')

    patch('verify','    if !signature.lines().any','        return Err(','''    if !crate::ffi::at_scheme(signature.as_bytes()).unwrap() {
''')
    patch('verify','    if actual != expected {','        return Err(','''    if !crate::ffi::at_exports(symbols.as_bytes(),delivery).unwrap() {
''')
    p=src/'hybrid_verify.rs'
    markers=p.read_text().split('for needle in [',1)[1].split('] {',1)[0]
    body('hybrid_verify','no_wgsl_payload','''    let code=crate::ffi::at_wgsl(bytes).unwrap();
    if code==0 {return Ok(())}
    let markers=['''+markers+'''];
    let text=String::from_utf8_lossy(markers[(code-1)as usize]);
    Err(format!("{SURFACE_LIB} contains raw WGSL marker `{text}`; build with --cfg exact_baked_shaders"))''')
    with (src/'tool.rs').open('a') as f:
        f.write(Path('oracle/adapter/module.rs').read_text())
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
    body('world_table','parse_worlds_value','    at_read_worlds(&value.to_string(),Path::new("app.json"))')
    patch('world_table','    let value: serde_json::Value =','\n}', '    at_read_worlds(&text,&app_json)')
    with (src/'world_table.rs').open('a') as f:
        f.write(Path('oracle/adapter/worlds.rs').read_text())
    body('build','build_with',Path('oracle/adapter/build.rs').read_text())
    patch('sdk','                release\n                    .lines()', '\n            })','''                crate::ffi::at_jdk(release.as_bytes()).unwrap()''')
    patch('sdk','            name.as_encoded_bytes().starts_with', '                && file.path()', '''            crate::ffi::at_std(name.as_encoded_bytes()).unwrap()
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
