"""Generate caller-side Rust substitution controls in the private comparison binaries.

Each binding fault is also run with the surrounding public operation
returning the original Rust answer. Internal packet builders don't have
individual Rust bodies. Their public parent is the comparison boundary.
"""
from adapter_controls import once

# Substitute at the public call boundary only after the K function returned.
CONTROL = """
static ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static HIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn observe<T>(adapter: impl FnOnce() -> T, stock: impl FnOnce() -> T) -> T {
    ACTIVE.store(true, std::sync::atomic::Ordering::Relaxed);
    let result = adapter();
    ACTIVE.store(false, std::sync::atomic::Ordering::Relaxed);
    if HIT.swap(false, std::sync::atomic::Ordering::Relaxed) && std::env::var_os("XCLI_STOCK").is_some() {
        std::hint::black_box(result);
        let answer = stock();
        eprintln!("XCLI_STOCK used");
        answer
    } else {
        result
    }
}
"""

# A second fault per binding uses an alternate operand or a well-formed
# replacement. The same fault is present in the stock-substitution trial.
INPUT = {
    'migration_open':'count=0',
    'admit_requests':'key=&key[..0]', 'admit_locale':'name=&b"x"[..]',
    'admit_finding':'host=&b"other"[..]',
    'replay':'input=&[][..]', 'revision':'root=&b"other"[..]', 'why':'host=true',
    'why_result':'subject=&b"other"[..]', 'record_append':'a=&b"other"[..]',
    'receipt_field':'steps=0', 'lookup':'has_app=false', 'setup_probe':'found=!found', 'setup':'check=!check',
    'signing_unavailable':'host=&b"other"[..]', 'build':'tag=&b"other"[..]',
    'build_sdk':'found=true', 'sign_action':'reply=if reply==0 {0} else {1}',
    'step_line':'step=&b"other"[..]', 'android_stderr':'raw=&b"other"[..]',
    'android_packet':'permit=!permit', 'android_reply':'reply=if s.step==1 {0} else {reply}',
    'host_pack':'simulator=!simulator', 'archive_site':'line=line.wrapping_add(1)',
    'archive_advance':'failed=true', 'symbolicate':'target=false', 'symbols':'release=&b"other"[..]',
    'push':'raw=&raw[..0]', 'push_receipt':'syntax=&b"other"[..]',
    'push_pair':'left=if right.len()<=left.len() {right} else {left}', 'migrate':'prior=!prior', 'files_push':'name=&b"x"[..]',
}
OUTPUT = {
    'admit_ranges':'return Ok(0);',
    'admit_display':'return Ok(0);',
    'web_measure':'return Ok(2);', 'step_finish':'state.field=8; return Ok(8);',
    'session_next':'span[0]=4; return Ok(out_ret);',
    'session_step':'rows.committed=0; return Ok(0);',
    'files_begin':'return Ok(XcliMigrationFiles{count:0,used:1});',
    'files_select':'let mut span=out_ret; span.end=span.first; return Ok(span);',
    'android_begin':'let mut s=out_ret; s.direct=!s.direct; return Ok(s);',
}


def alternate(fn, test):
    key=fn.removeprefix('xcli_')
    if key not in INPUT and key not in OUTPUT:
        assert key in ('ios_build','macos','update','update_success','catalog_append','provider_commit'),key
        return '',''
    pre='let alt='+test.removeprefix('if ')+' && std::env::var_os("XCLI_ALT").is_some() && crate::ACTIVE.load(std::sync::atomic::Ordering::Relaxed);'
    if key in INPUT:
        arg,value=INPUT[key].split('=',1)
        pre+=f'let {arg}=if alt {{ {value} }} else {{ {arg} }};'
    post='if alt { eprintln!("XCLI_PROBE hit"); crate::HIT.store(true,std::sync::atomic::Ordering::Relaxed); '+OUTPUT.get(key,'return Ok(out_ret);')+' }'
    return pre,post

DIRECT = {
    'presentation_cases': [('projected::run(cwd,failure())','stock::run(cwd,failure())')],
    'sign_cases': [('check(i,true)', 'check(i,false)')],
    'stderr_cases': [('android_tail(raw)', 'original(raw)')],
    'android_cases': [('typed::build_android(r,release,profile,mode.clone())',
                       '{ LOG.take(); stock::build_android(r,release,profile,mode.clone()) }')],
    'host_cases': [('typed::'+f+'(&req, sdk)', '{ trace(); stock::'+f+'(&req, sdk) }')
                   for f in ('resolve_host_pack_for_stamp','load_host_metadata_for_plan')],
    'setup_cases': [('controller::signing_unavailable(tag)', 'exact_cli::build_signing_unavailable(tag)'),
                    ('controller::run(tag, check, bits)', 'stock(tag, check, bits)'),
                    ('controller::setup(&r)', '(op.handler)(&r)')],
    'kverify': [('verify::one(s)', 'original::one(s)'), ('answer(doc)', 'original::probe(doc,false)')],
    'kwhy': [('why::route(s, h, p)', 'stock::route(s, h, p)'),
             ('why::emit(subject, result.clone())', 'stock::emit(subject, result.clone())')],
}


def driver(binary, source, w):
    body=source.read_text()
    for actual,stock in DIRECT.get(binary,[]):
        body=once(body,actual,'observe(|| '+actual+', || '+stock+')')
    if binary=='kverify':
        body+='\n#[path="stock_replay.rs"] mod original;\n'
    elif binary=='kwhy':
        adapter=once((w/'why.rs').read_text(),'|_,_|value.map(exact_session_api::Why::Build)',
            '|_,app| if app {value.map(exact_session_api::Why::Build)} else {Err("missing app".to_owned())}')
        (w/'control_why.rs').write_text(adapter)
        body=once(body,'mod why;','#[path="control_why.rs"] mod why;')+'\nmod stock;\n'
        start=body.index('why::select(root, src, ||')
        end=body.index(';\n        if let Some(p)',start)
        body=body[:start]+'observe(|| '+body[start:end]+', || stock::select(root, src, || read(&data, fail)))'+body[end:]
    elif binary=='step_cases':
        body=once(body,'typed::emit_line(e,&mut b);','''let b=observe(
            || { typed::emit_line(e,&mut b); b },
            || { let mut log=Log{fail,..Default::default()}; stock::emit_line(e,&mut log); log });''')
    elif binary=='kprobes':
        body=once(body,'fn has_macos_sdk(', 'fn typed_sdk(')
        body=once(body,'fn publish_web(', 'fn typed_web(')
        body+="""
mod stock { use super::*; include!("stock_probes.rs"); }
fn has_macos_sdk(path:&Path)->bool {
    observe(|| typed_sdk(path), || stock::has_macos_sdk(path))
}
fn publish_web(o:&exact_static_web::Build, t:&str)->exact_op::Envelope {
    let dir=tempfile::tempdir().unwrap();
    let scratch=exact_static_web::Build {
        app:o.app.clone(), out:dir.path().join("site"), development:o.development, fragment:None
    };
    observe(|| typed_web(&scratch,t), || stock::publish_web(o,t))
}
"""
    elif binary in ('build_cases','symbol_cases','migration_cases','push_cases'):
        stock={'build_cases':'stock(&r)', 'symbol_cases':'(op.handler)(r)',
               'migration_cases':'(op.handler)(&r)', 'push_cases':'(op.handler)(&req)'}[binary]
        start=body.rindex('let actual = ')+len('let actual = ')
        end=body.index(');\n',start)+1
        if binary=='migration_cases':
            # A one-byte prefix is valid only if the initial loan covers it.
            control=once((w/'migrate.rs').read_text(),'let mut names = Vec::new();','let mut names = vec![120u8];')
            (w/'control_migrate.rs').write_text(control)
        body=body[:start]+'observe(|| '+body[start:end]+', || '+stock+')'+body[end:]
    else:
        assert binary in DIRECT,binary
    if binary=='migration_cases':
        body=once(body,'include!("migrate.rs");','include!("control_migrate.rs");')
    path=w/('stock_control_'+binary+'.rs')
    path.write_text(body+'\n'+CONTROL)
    return path
