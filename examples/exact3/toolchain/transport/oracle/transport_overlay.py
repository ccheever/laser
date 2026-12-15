"""Route the disposable workspace's fetch, release and HTTP bodies to the K graph."""
from pathlib import Path
import shutil

def install_transport(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_transport.rs')
    with (src/'lib.rs').open('a') as f:f.write('\nmod xtc_transport;\n')
    s=(src/'release.rs').read_text()
    for name,body in {
        'parse':"""    let row=crate::xtc_transport::parse_record(bytes,commit,target)?;
        let archive=|(hash,archive_bytes)| Archive {hash,archive_bytes};
        Ok(Self{commit:row.commit,tree:row.tree,version:row.version,target:row.target,
            core:archive(row.core),parts:row.parts.into_iter()
                .map(|(name,v)|(name,archive(v))).collect()})""",
        'verify_selected_archives':"""    let pins=self.archives().map(|(name,a)|(name,a.hash.as_str(),a.archive_bytes)).collect::<Vec<_>>();
        crate::xtc_transport::archives(&self.commit,usage,&pins,fetch,
            |bytes,hash|unpack(bytes,hash,&self.target),
            |hash,bytes,files|accept(VerifiedArchive {hash,bytes,#[cfg(unix)] files}))""",
        'check_manifest':'    unreachable!("checked by the archive job")',
        'staged_file':'crate::xtc_transport::staged_file(directory,bytes,mode)',
        'sync_after_replace':'crate::xtc_transport::sync_after_replace(directory,object)',
        'verify_head':'observe("verify", "head", 1); crate::xtc_transport::verify_head(bytes,key)',
        'read_object':'''crate::xtc_transport::read_object(path,limit,exact,kind,code,|absolute,invalid|{
        if absolute{regular(parent,path,code,invalid)}
        else{open_confined(parent,path,code,invalid)}
    })''',
        'trusted_key':"""crate::xtc_transport::trusted_key(cfg!(debug_assertions),
        option_env!("EXACT_TOOLCHAIN_PUBLIC_KEY_HEX"),
        ||std::env::var("EXACT_TOOLCHAIN_DEV_PUBLIC_KEY_HEX").ok())""",
        'unix_time':"""match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d)=>crate::xtc_transport::unix_time(false,d),
        Err(e)=>crate::xtc_transport::unix_time(true,e.duration()),
    }""",
        'observe':"""if let Some(line)=crate::xtc_transport::observe(cfg!(debug_assertions),
        ||std::env::var_os("EXACT_TOOLCHAIN_WORK_COUNTS").is_some(),operation,kind,bytes) {
        eprintln!("{line}");
    }""",
        'commit_name': 'crate::xtc_transport::name(1,commit)',
        'blob_name':'crate::xtc_transport::name(2,hash).unwrap()',
        'signed_message':'crate::xtc_transport::message(head)',
        'is_valid_semver_label':'crate::xtc::xtc_release_is_valid_semver_label(v.as_bytes()).unwrap()',
        'signature_hex':'''let mut v=vec![0;2*bytes.len()];
    assert!(crate::xtc::xtc_release_signature_hex(bytes,&mut v).unwrap());
    String::from_utf8(v).unwrap()''',
        'decode':'''let mut dst=[0;N];
    crate::xtc::xtc_release_decode(value.as_bytes(),&mut dst).unwrap().then_some(dst)''',
    }.items():s=replace(s,name,'    '+body)
    (src/'release.rs').write_text(s)
    s=(src/'fetch.rs').read_text()
    s=replace(s,'current',"""        let flags=crate::xtc_transport::policy(cfg!(debug_assertions),false);
        Self{allow_loopback_http:flags&1!=0,allow_dev_ca_bundle:flags&2!=0}""")
    s=replace(s,'dev_ca_bundle','        crate::xtc_transport::dev_bundle(self.allow_dev_ca_bundle,|key|std::env::var_os(key))')
    s=s.replace('if let Some(url) = path.to_str().filter(|url| local::located(url)) {',"""
        let spelling=path.to_str();
        let flags=crate::xtc_transport::policy(cfg!(debug_assertions),spelling.is_some_and(local::located));
        if flags&4!=0 {
            let url=spelling.unwrap();""")
    s=replace(s,'head','        self.xtc_object(0,"",None).map(Option::unwrap)')
    s=replace(s,'optional_trust','        self.xtc_object(3,relative,Some(limit))')
    s=replace(s,'optional_catalog_page','        self.xtc_object(4,sha256,Some(limit))')
    s=replace(s,'record','        self.xtc_object(5,name,None).map(Option::unwrap)')
    s=replace(s,'archive','        self.xtc_object(6,hash,size).map(Option::unwrap)')
    a=s.index('    fn optional_metadata(')
    b=s.index('    #[cfg(any(unix, test))]',a)
    s=s[:a]+Path(__file__).with_name('route.rs').read_text()+s[b:]
    s=s.replace("base: base.trim_end_matches('/'),",'base,')
    a=s.index('        let millis = match timeout')
    b=s.index('        Ok(Self(Instant',a)
    s=s[:a]+'        let millis=crate::xtc_transport::timeout(timeout.as_deref())?;\n'+s[b:]
    s=replace(s,'expired','        crate::xtc_transport::deadline_failure(8,object,"")')
    s=replace(s,'remaining','        crate::xtc_transport::remaining(self.0,object)')
    s=replace(s,'run','        crate::xtc_transport::worker(self.0,object,read)')
    for name,optional in [('get',False),('get_optional',True)]:
        call='get_bounded_optional' if optional else 'get_bounded'
        wrap='' if optional else '.map(Some)'
        publish='' if optional else '.map(Option::unwrap)'
        s=replace(s,name,f"""        crate::xtc_transport::download(self.deadline.0,object,kind,{str(optional).lower()},|left|{{
            let url=crate::xtc_transport::url(self.base,object);
            let dev_ca=self.policy.dev_ca_bundle();
            http::{call}(&url,object,limit,left,unavailable,bounds,
                self.policy.allow_loopback_http,dev_ca.as_deref()){wrap}
        }}){publish}""")
    (src/'fetch.rs').write_text(s)
    s=(src/'http.rs').read_text()
    s=replace(s,'validate_origin_url','    crate::xtc_transport::origin(base,allow_loopback_http)')
    a=s.index('    let named =',s.index('pub fn get_bounded_optional'))
    b=s.index('    let deadline =',a)
    s=s[:a]+s[b:]
    a=s.index('fn build_tls_config(')
    b=s.index('/// Validates an origin URL:',a)
    s=s[:a]+s[b:]
    a=s.index('    let tls = if url.starts_with(')
    b=s.index('    let remaining = deadline.remaining(',a)
    s=s[:a]+"""    let loaded=crate::xtc_transport::roots(url,path_label,dev_ca_bundle,cfg!(target_os="macos"),
        ||std::env::var_os("SSL_CERT_FILE").map(PathBuf::from),|path,object,fix|{
            let reader=object.clone();
            deadline.run(&object,move ||read_ca_bundle(&path,&reader,&fix,deadline))
        })?;
    let roots=match loaded {
        Some(certs)=>ureq::tls::RootCerts::Specific(Arc::new(certs)),
        None=>ureq::tls::RootCerts::PlatformVerifier,
    };
    let tls=ureq::tls::TlsConfig::builder().root_certs(roots).build();
"""+s[b:]
    a=s.index('    let status = response.status()')
    b=s.index('\n}',a)
    s=s[:a]+'''    let status=response.status().as_u16();
    let headers=response.headers().get_all("content-length").iter()
        .map(|v|v.as_bytes().to_owned()).collect::<Vec<_>>();
    crate::xtc_transport::response(status,&headers,response.body_mut().as_reader(),
        path_label,limit,unavailable,bounds,|err|{
            err.get_ref().and_then(|e|e.downcast_ref::<ureq::Error>())
                .map(|e|map_error_ref(e,path_label,unavailable))
        })'''+s[b:]
    s=replace(s,'read_ca_bundle',"""    let der=crate::xtc_transport::bundle(object,fix,|| {
        let flags=OFlags::RDONLY|OFlags::NONBLOCK|OFlags::CLOEXEC;
        rustix::fs::open(path,flags,Mode::empty()).map(File::from).map_err(|e|e.to_string())
    },||deadline.remaining(object),thread::sleep)?;
    Ok(der.iter().map(|v|ureq::tls::Certificate::from_der(v).to_owned()).collect())""")
    s=replace(s,'map_error_ref','    crate::xtc_transport::map_error(err,path_label,unavailable)')
    s=replace(s,'tls_client_refusal','    unreachable!("dispatched inside the K transport error mapper")')
    s=replace(s,'trust_store_remedy','''    let file=set.contains(&"SSL_CERT_FILE");
    let dirs=if set.contains(&"SSL_CERT_DIR") {b"x" as &[u8]} else {b""};
    crate::xtc_transport::error_response(2,true,file,"No CA certificates were loaded","",dirs,"","").remedy.unwrap()''')
    (src/'http.rs').write_text(s)
