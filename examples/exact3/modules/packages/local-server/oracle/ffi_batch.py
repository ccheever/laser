"""Replay the same generated stream at both sides of the public ABI."""

def batch_source():
    return '\n'.join((root/'oracle'/file).read_text() for file in ('ffi_inputs.rs','ffi_batch.rs'))

def reference_batch(base,dest,ref):
    # Always restore a pristine package before compiling the reference,
    # including when "integrate" is run without harvest or after interruption.
    (base/'build.rs').unlink(missing_ok=True)
    for p in (ref/'src').glob('*.rs'):
        if (base/'src'/p.name).read_bytes()!=p.read_bytes():
            shutil.copyfile(p,base/'src'/p.name)
    ex=base/'examples'
    ex.mkdir(exist_ok=True)
    (ex/'ffi_reference.rs').write_text('''use exact_pkg_local_server::ffi::*;
fn path(_: &str, _: &[&str], _: (bool,i32,i32,i64)) {}
fn main() {
    let rows = batch(None);
    std::fs::write(std::env::args().nth(1).unwrap(), &rows).unwrap();
    println!("{}", rows.len()/6);
}
'''+batch_source())
    run('cargo','build','--offline','--locked','-p',pkg,'--example','ffi_reference',cwd=dest)
    answers=work/'abi-answers.bin'
    answers.unlink(missing_ok=True)
    n=int(run(target/'debug/examples/ffi_reference',answers).strip())
    data=answers.read_bytes()
    assert n>=1_000_000 and len(data)==6*n
    # First live case is the reviewer's host=port=7 and id=(1<<40)+1.
    assert data[:6]==bytes([254,252,4,2,4,1]),data[:6]
    return dict(rows=n,sha256=hashlib.sha256(data).hexdigest())

def batch_binding():
    abi=(work/'abi/local.rs').read_text()
    def mark(m):
        name=m[1]
        label='"'+name+'"'
        if name=='ls_ffi':
            label='["ls_ffi:0","ls_ffi:1","ls_ffi:2","ls_ffi:3","ls_ffi:4"][op as usize]'
        return m[0]+'\n    crate::k::event('+label+');'
    traced=re.sub(r'pub fn (ls_\w+)\([^{}]*\) -> Result<[^{}]*\{(?:.*?LaserError::from_status\(st\)\?;)',mark,abi,flags=re.S)
    assert traced.count('crate::k::event(')==abi.count('pub fn ls_')>0
    return traced+'\n'+(root/'oracle/ffi_trace.rs').read_text()

def adapter_batch(base,dest,stats):
    # One test binary for the real adapter and another for isolated
    # substitutions. Do not change Rust's original tests or their counts.
    test_name='generated_abi::compare_exports'
    lib=base/'src/lib.rs'
    ffi=base/'src/ffi.rs'
    adapter=(root/'oracle/adapter/ffi.rs').read_text()
    (work/'traced.rs').write_text(batch_binding())
    ffi.write_text(adapter)
    lib.write_text(lib.read_text()+'''
#[cfg(test)]
#[allow(unsafe_code)]
mod generated_abi {
use crate::ffi::*;
use crate::k::path;
#[test]
fn compare_exports() {
    let answers=std::fs::read(std::env::var("ABI_ANSWERS").unwrap()).unwrap();
    let rows=batch(Some(&answers));
    println!("ABI_CHECKED {} {}",rows.len()/6,crate::k::count());
}
'''+batch_source()+'\n}\n')
    def compile_tests():
        log=run('cargo','test','--offline','--locked','-p',pkg,'--lib','--no-run',
                '--message-format=json',cwd=dest)
        rows=[json.loads(x) for x in log.splitlines() if x.startswith('{')]
        exe,=[x['executable'] for x in rows if x.get('reason')=='compiler-artifact'
              and x.get('executable') and x['profile']['test']]
        return exe
    def execute(exe,fault=''):
        args=[exe,test_name,'--exact','--show-output','--test-threads=1']
        commands.append(('ABI_FAULT='+fault+' ' if fault else '')+'ABI_ANSWERS=$WORK/abi-answers.bin $ABI_TEST '+' '.join(args[1:]))
        result=subprocess.run(args,cwd=base,env=dict(env,ABI_ANSWERS=str(work/'abi-answers.bin'),ABI_FAULT=fault),
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        log=result.stdout
        (work/('abi-'+(fault or 'positive')+'.log')).write_text(log)
        if not fault:
            assert result.returncode==0 and f'test {test_name} ... ok' in log,log[-1500:]
            n,paths=map(int,re.search(r'ABI_CHECKED (\d+) (\d+)',log).groups())
            assert n==stats['rows'] and paths==n*len(entry_paths)
            stats.update(traces=paths,entries=len(entry_paths))
            print('ABI comparisons',stats,flush=True)
            return
        assert result.returncode==101 and f'test {test_name} ... FAILED' in log,log[-1000:]
        diagnosis={'A8':'ABI trace nativeListenerPort','A9':'ABI answer'}.get(fault,'ABI trace '+fault)
        assert diagnosis in log and 'ABI_FAULT '+fault+'\n' in log,log[-1000:]
        return diagnosis
    execute(compile_tests())
    # The first row has two fresh empty handles. Each injected shortcut
    # gives the original answer for that row, without requesting K's
    # decision. Drop still owns cleanup. A9 deliberately returns a wrong code.
    create='Box::into_raw(Box::new(ExactLocalServerHandle { session: Mutex::default() }))'
    bypass={
        'nativeCreateSession':'return '+create+' as i64;',
        'nativeBindLoopback':'return -2;',
        'nativeListenerPort':'return -4;',
        'nativeCloseListener':'return 4;',
        'nativeDestroySession':'unsafe { drop(Box::from_raw(h as *mut ExactLocalServerHandle)) }; return;',
        'exact_local_server_session_create':'return '+create+';',
        'exact_local_server_bind_loopback':'return Status::NonLoopbackHost;',
        'exact_local_server_close_listener':'return Status::UnknownListener;',
        'exact_local_server_session_destroy':'unsafe { drop(Box::from_raw(slot.replace(std::ptr::null_mut()))) }; return;',
    }
    names=[]
    def inject(m):
        name=m[1]
        names.append(name)
        code=m[0]+'\n    if abi_fault("'+name+'") { '+bypass[name]+' }'
        if name=='nativeListenerPort':
            code+='\n    if h != 0 && id > (1i64 << 40) && abi_fault("A8") { return -4; }'
        if name=='nativeBindLoopback':
            code+='\n    if h != 0 && host == 7 && port == 7 && abi_fault("A9") { return -3; }'
        return code
    mutant=re.sub(entry_decl,inject,adapter)
    assert sorted(names)==sorted(bypass)==sorted(entry_paths)
    ffi.write_text(mutant+'''
fn abi_fault(name: &str) -> bool {
    // JNI create/destroy delegate to C. Exercise the standalone C
    // invocation, after the five JNI traces have already been checked.
    if name.starts_with("exact_") && crate::k::count()%9<5 { return false; }
    let selected=std::env::var("ABI_FAULT").as_deref()==Ok(name);
    if selected { eprintln!("ABI_FAULT {name}"); }
    selected
}
''')
    exe=compile_tests()
    stats['rejected']={name:execute(exe,name) for name in names+['A8','A9']}
    print('ABI substitutions rejected',len(stats['rejected']),flush=True)
    return stats
