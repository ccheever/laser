from pathlib import Path

def extract(tree,work):
    src=tree/'toolchain/src'
    release,fetch,http,lib=[(src/(n+'.rs')).read_text() for n in ('release','fetch','http','lib')]
    def body(text,prefix):
        i=text.index(prefix)
        return text[i:text.index('\n}',i)+2]+'\n'
    (work/'sync_reference.rs').write_text(body(release,'pub fn sync_after_replace('))
    trust=(tree/'trust/src/lib.rs').read_text()
    root_limit=next(line for line in trust.splitlines() if line.startswith('pub const ROOT_LIMIT:'))
    (work/'parent_reference.rs').write_text(root_limit+'\n'+body(release,'pub fn read_initial_root('))
    code=body(lib,'fn hex(')+body(lib,'fn refuse(')+body(release,'pub(crate) fn decode<')
    i=fetch.index('        let millis = match timeout')
    code+='const MAX_TIME_MS:u64=60_000;\nfn stock_timeout(timeout:Option<std::ffi::OsString>)->Result<u64>{\n'+fetch[i:fetch.index('        Ok(Self(Instant',i)]+'Ok(millis)\n}\n'
    # Feed raw observations to the original status, header and body branches.
    # Body read errors and deadlines use the live workspace and private tests.
    code+='''fn stock_response(mut response:Wire,limit:u64)->Result<Option<Vec<u8>>>{
    let unavailable="missing";
    let bounds="bounds";
    let path_label="data";
'''
    i=http.index('    let named =',http.index('pub fn get_bounded_optional'))
    code+=http[i:http.index('    let deadline =',i)]
    i=http.index('    let status = response.status()')
    code+=http[i:http.index('    if let Err(err) = read_res',i)]
    code+='    read_res.unwrap();\n'
    i=http.index('    if body.len() as u64 > limit',i)
    code+=http[i:http.index('\n}',i)+2]+'\n'
    # Only the two size observations are supplied to the stock final
    # read check. Keep the labels and refusal expressions from the pin.
    code+='fn name_guard(k:u32,sha256:&str)->Result<()> {let hash=sha256;\n'
    for k,text,first,stop in [(4,fetch,'if !hex(sha256, 64)','self.optional_metadata(format!("catalog/'),(6,fetch,'if !hex(hash, 64)','let name = blob_name(hash)')]:
        i=text.index(first)
        code+=f'if k=={k} {{'+text[i:text.index(stop,i)]+'}\n'
    code+='Ok(())}\n'
    i=release.index('    if bytes.len() as u64 != size || reader.get_ref()')
    j=release.index('    Ok(bytes)',i)
    code+='fn changed(kind:&str,bytes:&[u8],size:u64,observed:u64)->Result<()> {let invalid="invalid";\n'
    code+=release[i:j].replace('reader.get_ref().metadata().map_err(reading)?.len()', 'observed')+'Ok(())}\n'
    (work/'reference.rs').write_text(code)
    clock=fetch[fetch.index('    fn expired('):fetch.index('\n}',fetch.index('    fn expired('))]
    get=fetch[fetch.index('    fn get('):fetch.index('\n}',fetch.index('    fn get('))]
    (work/'clock_reference.rs').write_text("impl Deadline {\n"+clock+"\n}\nimpl Download<'_>{\n"+get+"\n}\n")
    import re
    structs=release[release.index('struct Archive {'):release.index('pub fn read(')]
    structs=re.sub(r'(?m)^\s*#\[(?:derive|serde)[^\n]*\n','\n',structs)
    methods=release[release.index('    fn archives('):release.index('\n}',release.index('    fn archives('))]
    (work/'archive_reference.rs').write_text(structs+'impl CommitRecord {\n'+methods+'\n}\n')
    route=fetch[fetch.index('    #[cfg(any(unix, test))]'):fetch.index('\n}',fetch.index('    #[cfg(any(unix, test))]'))]
    policy=fetch[fetch.index('struct TransportPolicy'):fetch.index("\nimpl<'a> Origin")]
    (work/'route_reference.rs').write_text(policy+"impl<'a> Origin<'a> {\n"+route+"\n}\n")
    error=body(http,'fn ca_refusal(')+body(http,'fn map_error_ref(')+body(http,'fn tls_client_refusal(')+body(http,'fn trust_store_remedy(')
    tls=body(http,'fn tls_client_refusal(')
    linux=tls.replace('fn tls_client_refusal(', 'fn linux_refusal(').replace('path_label: &str)', 'path_label: &str,file:bool,paths:&str)')
    linux=linux.replace('#[cfg(target_os = "linux")]','').replace('let file = std::env::var_os("SSL_CERT_FILE").is_some();','')
    linux=linux.replace('std::env::var_os("SSL_CERT_DIR")','Some(std::ffi::OsString::from(paths))')
    other=tls[:tls.index('#[cfg(')].replace('tls_client_refusal','platform_refusal')+tls[tls.index('let reason = format!("{path_label}: the TLS client'):]
    (work/'errors_reference.rs').write_text(error+linux+other)
    i=http.index('    use rustls::pki_types::{pem::PemObject, CertificateDer};')
    j=http.index('    Ok(certs)',i)
    section=http[i:j].replace('ureq::tls::Certificate::from_der(der.as_ref()).to_owned()','der.as_ref().to_vec()')
    (work/'pem_reference.rs').write_text('fn decode_pem(bytes:&[u8])->std::result::Result<Vec<Vec<u8>>,String>{\n    let refused=|s:String|s;\n'+section+'    Ok(certs)\n}\n')
    # Substitute a scripted nonblocking file and clock, keeping Read::take,
    # read_to_end, the wait policy and the original error handling.
    read=body(http,'fn read_ca_bundle(')
    read=read[:read.index('    #[cfg(unix)]')]+'    let file=open(path).map_err(|e|refused(format!("cannot open it ({e})")))?;\n'+read[read.index('    let mut bytes = Vec::new();'):]
    read=read.replace("ureq::tls::Certificate<'static>","Vec<u8>").replace('ureq::tls::Certificate::from_der(der.as_ref()).to_owned()','der.as_ref().to_vec()')
    limit=next(line for line in http.splitlines() if line.startswith('const CA_BUNDLE_LIMIT:'))
    (work/'bundle_reference.rs').write_text(limit+'\n'+body(http,'fn ca_refusal(')+read)
    i=fetch.index('    fn expired(')
    with (work/'bundle_reference.rs').open('a') as f:
        f.write('impl Deadline {\n'+fetch[i:fetch.index('    pub(crate) fn remaining(',i)]+'}\n')
    cfg=body(http,'fn build_tls_config(')
    cfg=cfg.replace('Result<ureq::tls::TlsConfig>','Result<Option<Vec<u8>>>')
    cfg=cfg[:cfg.index('    #[cfg(')]+'''    let env_ca=if mac {
        setting().map(|path|("SSL_CERT_FILE",path))
    }else{None};
'''+cfg[cfg.index('    let test_ca ='):]
    cfg=cfg.replace('    deadline: Deadline,','    deadline: Deadline, mac: bool,')
    cfg=cfg.replace('ureq::tls::RootCerts::Specific(Arc::new(certs))','Some(certs)').replace('ureq::tls::RootCerts::PlatformVerifier','None')
    cfg=cfg[:cfg.index('    Ok(ureq::tls::TlsConfig::builder()')]+'    Ok(roots)\n}\n'
    (work/'roots_reference.rs').write_text(limit+'\n'+body(http,'fn ca_refusal(')+cfg)
    # Compile both sides of the debug-only lookup without reading a host
    # environment variable. Keep the body and its lazy fallback intact.
    code=''
    for debug in (0,1):
        pin=body(release,'pub fn trusted_key(').replace('trusted_key()',f'key{debug}(pin:Option<&str>,probe:impl FnOnce()->Option<String>)')
        pin=pin.replace('option_env!("EXACT_TOOLCHAIN_PUBLIC_KEY_HEX")','pin').replace('std::env::var("EXACT_TOOLCHAIN_DEV_PUBLIC_KEY_HEX").ok()','probe()')
        code+=pin.replace('#[cfg(debug_assertions)]','' if debug else '#[cfg(any())]')
    clock=body(release,'pub fn unix_time(').replace('unix_time()','clock(now:SystemTime)').replace('SystemTime::now()','now')
    observe=body(release,'pub fn observe(').replace('observe(operation','observation(debug:bool,probe:impl FnOnce()->bool,operation').replace('bytes: usize) {','bytes: usize)->Option<String>{')
    observe=observe.replace('cfg!(debug_assertions)','debug').replace('std::env::var_os("EXACT_TOOLCHAIN_WORK_COUNTS").is_some()','probe()')
    observe=observe.replace('eprintln!(', 'return Some(format!(').replace(' {bytes}");',' {bytes}"));')
    (work/'settings_reference.rs').write_text(code+clock+observe[:-2]+'    None\n}\n')
    first=body(http,'pub fn get_bounded_optional(')
    start=first.index('    let named =')
    first=first[:start]+first[first.index('    let deadline =',start):]
    first=first[:first.index('    let status = response.status()')]+'    response.finish()\n}\n'
    # Replace only the effects. GET parameters still flow through the
    # stock builder chain and 404 is projected by the public wrapper.
    (work/'attempt_reference.rs').write_text(first+body(http,'pub fn get_bounded(')+body(http,'impl Deadline {'))
