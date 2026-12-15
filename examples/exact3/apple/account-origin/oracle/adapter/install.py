"""Install the ABI overlay in a private copy, retaining every test byte."""
import os
import re
import shutil
from pathlib import Path

here = Path(__file__).parent

def part(text, start, end, replacement):
    lo = text.index(start)
    hi = text.index(end,lo)
    return text[:lo]+replacement+'\n'+text[hi:]

def install(crate, work):
    src=crate/'src'
    trace=work/'trace'
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    os.environ['AO_TRACE']=str(trace)
    bindings=(work/'abi/origin.rs').read_text()
    # A marker after status validation records one actual call per test
    # thread and entry. Worker names do not count as test coverage.
    def trace_call(match):
        return match[0]+'''
    thread_local! { static RECORDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if !RECORDED.replace(true) {
        let test = std::thread::current();
        let name = test.name().unwrap_or("worker").replace('/', "_");
        let dir = std::path::PathBuf::from(env!("AO_TRACE"));
        std::fs::write(dir.join(format!("{name}--ENTRY")), []).unwrap();
    }'''.replace('ENTRY', match[1])
    bindings,n=re.subn(r'^pub fn ((?:ao_|aa_)\w+)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',trace_call,bindings,flags=re.M)
    assert n
    (src/'k.rs').write_text(bindings)
    with (src/'lib.rs').open('a') as f: f.write('\nmod k;\n')
    (crate/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("AO_LIB"));
    println!("cargo:rustc-link-lib=static=origin");
    println!("cargo:rerun-if-changed={}/liborigin.a", env!("AO_LIB"));
}
''')
    os.environ['AO_LIB']=str(work/'abi')
    host=(src/'host.rs').read_text()
    host=part(host,'pub fn wait_ns(settled:', 'fn off_main(', (here/'wait.rs').read_text())
    from .host import adapt
    (src/'host.rs').write_text(adapt(host,part))
    carrier=(src/'carrier.rs').read_text().replace('use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};','')
    carrier=part(carrier,'pub(crate) struct Inbox','pub(crate) struct HostTransport',(here/'inbox.rs').read_text())
    carrier=part(carrier,'pub fn encode_headers','#[cfg(test)]',(here/'headers.rs').read_text())
    carrier=part(carrier,'method: "POST"', 'body: form', '''method: token(0), url:endpoint.as_str().into(),
            headers:vec![(token(1), token(2)), (token(3), token(4))],''')
    carrier=part(carrier,'if state.cancelled','self.carrier.send(request, done);','''if !crate::k::ao_gate(&mut *state,false).unwrap(){
            return Err(AuthError::TokenTransport);
        }''')
    carrier=part(carrier,'match answer.recv_timeout','\n    }\n}', '''let received=answer.recv_timeout(Duration::from_secs(crate::k::ao_timeout().unwrap()));
        let (response,status,body)=match received {
            Ok(Answer::Response{status,body,..})=>(true,status,body),
            _=>(false,0,Vec::new()),
        };
        match crate::k::ao_token_result(response,status.into()).unwrap(){
            1=>TokenResponse::from_json(&body),
            2=>Err(TokenResponse::refusal(status,&body)),
            _=>Err(AuthError::TokenTransport),
        }''')
    (src/'carrier.rs').write_text(carrier)
    ffi=(src/'ffi.rs').read_text().replace('match end {','match crate::k::ao_sheet(end).unwrap() {')
    ffi=ffi.replace('match (u16::try_from(status), headers)', 'match crate::k::ao_response(status, headers.is_some()).unwrap()')
    ffi=ffi.replace('(Ok(status), Some(headers)) => Answer::Response {\n            status,\n            headers,','0 => Answer::Response {\n            status:status as u16,\n            headers:headers.unwrap(),')
    ffi=ffi.replace('(Ok(_), None) =>','1 =>').replace('(Err(_), _) =>','kind =>').replace('kind: match status','kind: match kind').replace('-2 => FailureKind','2 => FailureKind').replace('-3 => FailureKind','3 => FailureKind')
    ffi=part(ffi,'        let (auth, _) = read_record(&read)?;', '    };\n    let viewport', (here/'prepare.rs').read_text())
    ffi=part(ffi,'        false => unsafe { CStr::from_ptr(ptr) }','    }\n}', '        false => lossy(unsafe { CStr::from_ptr(ptr) }.to_bytes()),')
    ffi=ffi.replace('String::from_utf8_lossy(bytes(callback, len)).into_owned()', 'lossy(bytes(callback, len))').replace('String::from_utf8_lossy(&body).into_owned()', 'lossy(&body)')
    ffi=part(ffi,'            message:\n                "the carrier', '        },', '            message: header_failure(),')
    (src/'ffi.rs').write_text(ffi+(here/'lossy.rs').read_text())
    launch=(src/'launch.rs').read_text()
    launch=part(launch,'pub fn read_record','/// Everything the door opens',(here/'record.rs').read_text())
    launch=part(launch,'        let (auth, grants) = read_record(record)?;', '        let product = Product', (here/'opening.rs').read_text())
    launch=launch.replace('session: SESSION,','session: policy[0],').replace('silent: SILENT,','silent: Duration::from_secs(policy[1]),')
    (src/'launch.rs').write_text(launch)
    from .startup import adapt as startup
    (src/"startup.rs").write_text(startup((src/"startup.rs").read_text(),part))
    from .view import adapt as view
    (src/"view.rs").write_text(view((src/"view.rs").read_text()))
    return trace
