"""Stage the runtime adapter in an isolated workspace. All test sources stay byte-identical."""
import os, shutil, re
from pathlib import Path


# Every K entry of the staged crate records its first call in AT_TRACE and
# returns a default (or, with AT_POISON, all-ones) value without calling K
# when AT_SKIP names it. Neither
# variable is set for the evidence run, so the tests see the plain bindings.
SWITCH = '''
fn k_switch(name: &'static str) -> bool {
    use std::io::Write;
    static SEEN: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    if let Some(path) = std::env::var_os("AT_TRACE") {
        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        if !seen.contains(&name) {
            seen.push(name);
            let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(file, "{name}").unwrap();
        }
    }
    if std::env::var("AT_SKIP").as_deref() == Ok(name) {
        eprintln!("skipped {name}");
        // A CLI child's stderr stays inside the test that spawned it, so
        // the skip is also recorded in a file the child inherits.
        if let Some(path) = std::env::var_os("AT_SKIPPED") {
            let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(file, "{name}").unwrap();
        }
        return true;
    }
    false
}
// A skipped entry returns the type's default; with AT_POISON set it returns
// all ones (true for bool) instead, for entries whose default is a likely answer.
trait KPoison: Default { fn poison() -> Self; }
impl KPoison for bool { fn poison() -> Self { true } }
macro_rules! k_poison_int { ($($t:ty),*) => { $(impl KPoison for $t { fn poison() -> Self { !0 } })* } }
k_poison_int!(u32, u64, i32, i64);
fn k_skip<T: KPoison>(name: &'static str) -> Option<T> {
    if !k_switch(name) { return None; }
    Some(if std::env::var_os("AT_POISON").is_some() { T::poison() } else { T::default() })
}
'''

def instrument(bindings):
    names=[]
    def call(match):
        names.append(match[1])
        return match[0]+'\nif let Some(v) = k_skip("'+match[1]+'") { return Ok(v); }'
    head='pub mod ffi {\n'
    assert bindings.count(head)==1
    code=re.sub(r'(?m)^pub fn (at_\w+|cl_\w+|ms_\w+)\(.*? \{$',call,bindings.replace(head,head+SWITCH))
    assert names and len(names)==len(set(names))
    # With AT_HYBRID_TRANSCRIPT set (oracle/hybrid.py, chosen cases only),
    # at_hybrid_after's inputs and answer are appended for the K replay
    # vectors (oracle/hybrid_after.vec). Unset, the binding is unchanged.
    start=code.index('pub fn at_hybrid_after(')
    end=code.index('\n}\n',start)
    body=code[start:end]
    tail='    LaserError::from_status(st)?;\n    Ok(out_ret)'
    assert body.count(tail)==1
    body=body.replace(tail,TRANSCRIPT)
    return code[:start]+body+code[end:]

TRANSCRIPT = '''    LaserError::from_status(st)?;
    if let Some(path) = std::env::var_os("AT_HYBRID_TRANSCRIPT") {
        use std::io::Write;
        let hex = |v: &[u8]| if v.is_empty() { "-".to_string() } else { v.iter().map(|x| format!("{x:02x}")).collect() };
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(file, "C {options} {} {} {} {} {} {} {} {out_ret} {}", hex(a), hex(b), hex(classes), hex(exports), hex(dynsym), hex(symbols), hex(wdebug), state[21]).unwrap();
    }
    Ok(out_ret)'''

def stage(tree, work):
    root=work/'overlay'
    if root.exists():
        shutil.rmtree(root)
    shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    src=root/'android/tool/src'
    original=tree/'android/tool/src'
    return install(tree, work, root, src, original)

def install(tree, work, root, src, original):
    bindings=instrument((work/'abi/android.rs').read_text())
    (src/'android.rs').write_text(bindings)
    tool=src/'tool.rs'
    tool.write_text(tool.read_text()+'\ninclude!("android.rs");\n')
    # Link only the experimental crate and the integration test which includes tool.rs.
    (src.parent/'build.rs').write_text('fn main() {println!("cargo:rustc-link-search=native={}",std::env::var("AT_LIB").unwrap()); println!("cargo:rustc-link-lib=static=android");println!("cargo:rustc-link-arg-tests={}/libandroid.a",std::env::var("AT_LIB").unwrap());println!("cargo:rerun-if-env-changed=AT_OBJ");}\n')
    os.environ['AT_LIB']=str(work)
    import hashlib
    os.environ['AT_OBJ']=hashlib.sha256((work/'libandroid.a').read_bytes()).hexdigest()
    def replace(file, name, adapter):
        path=src/(file+'.rs')
        s=path.read_text()
        pattern=r'(?m)^(?:pub(?:\([^)]+\))? )?fn '+name+r'\b'
        start=re.search(pattern,s).start()
        end=s.index('\n}',start)+2
        path.write_text(s[:start]+adapter+s[end:])
    replace('world_table','world_stem',Path('oracle/adapter/world.rs').read_text().replace('ffi::','crate::ffi::').replace('Result<String, String>','Result<String>'))
    for file in ["verify","game","hybrid_verify"]:
        extra=[]
        for item in re.finditer(r'(?ms)^(?:pub(?:\([^)]+\))? )?fn (\w+)\b.*?^}', Path('oracle/adapter',file+'.rs').read_text()):
            name=item.group(1)
            if name in ['elf_result','dex_reason','launch_error']:
                extra.append(item.group())
            else:
                replace(file,name,item.group())
        if extra:
            with (src/(file+'.rs')).open("a") as out:
                out.write('\n'.join(extra))
    replace('game','measure',Path('oracle/adapter/game_measure.rs').read_text())
    with (src/'game.rs').open('a') as add:
        add.write('\n'+re.search(r'(?ms)^fn elf_result.*?^}',Path('oracle/adapter/verify.rs').read_text()).group()+'\n')
    from adapter.host import adapt
    adapt(src)
    for path in list(original.rglob('*tests.rs'))+list((original.parent/'tests').rglob('*.rs')):
        assert path.read_bytes()==(root/path.relative_to(tree)).read_bytes()
    return root

if __name__=='__main__':
    import subprocess
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'android-tool'
    root=stage(Path(os.environ['RUST_TREE']).resolve(),work)
    subprocess.run(['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-android-tool','--','--test-threads=1'],cwd=root,check=True)
