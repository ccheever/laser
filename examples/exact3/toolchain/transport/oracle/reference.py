from pathlib import Path

def extract(tree,work):
    src=tree/'toolchain/src'
    release,fetch,http,lib=[(src/(n+'.rs')).read_text() for n in ('release','fetch','http','lib')]
    def body(text,prefix):
        i=text.index(prefix)
        return text[i:text.index('\n}',i)+2]+'\n'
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
