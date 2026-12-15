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
