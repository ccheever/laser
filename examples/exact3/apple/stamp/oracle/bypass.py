"""Observe completed foreign calls. In a fresh process withhold one at a time."""
import os,re,subprocess
from pathlib import Path

# Distinct adapter decisions can use the same foreign function. Select
# the route from its ABI arguments, independently of the adapter source.
ROUTES = {
    'ast_impact': ('scope', ['root','app','platform','ios']),
    'ast_io': ('write', ['read','write']),
    'ast_walk': ('copy', ['size','copy']),
    'ast_event': ('done', ['start','done']),
    'ast_publication': ('(state >= 3)', ['stage','publish']),
    'ast_choose': ('(!selected.is_empty())', ['count','select']),
}

def entries():
    return set(Path(__file__).with_name('runtime.txt').read_text().split())

def require(observed, required):
    missing=required-set(observed)
    extra=set(observed)-required
    if missing or extra:
        raise AssertionError(f'missing K routes {sorted(missing)}, unexpected {sorted(extra)}')

def instrument(src):
    calls=[]
    def intercept(match):
        name=match[1]
        calls.append(name)
        route=f'"{name}"'
        if name in ROUTES:
            index,labels=ROUTES[name]
            values=','.join(f'"{name}/{label}"' for label in labels)
            route=f'[{values}][{index} as usize]'
        return match[0]+f'''
    let route={route};
    if crate::skip(route) {{
        eprintln!("withheld {{route}}");
        return Err(LaserError::UnknownStatus(u32::MAX));
    }}'''
    src=re.sub(r'^pub fn (ast_\w+)\(.*? -> Result<.*? \{',intercept,src,flags=re.M)
    def record(m):
        assert m[1] in calls
        return m[0]+f'\n    crate::observe(route);'
    src,n=re.subn(r'    let st = unsafe \{ laser_(ast_\w+)\(.*?\};',record,src)
    assert n==len(calls)>0,(n,len(calls))
    assert entries()=={n for n in entries() if n.split('/')[0] in calls}
    return src+'''
fn skip(name:&str)->bool {
    static TARGET:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    TARGET.get_or_init(||std::env::var("AST_SKIP").ok()).as_deref()==Some(name)
}
fn observe(name:&'static str) {
    use std::{collections::HashSet,sync::{OnceLock,Mutex},io::Write};
    static LOG:OnceLock<Option<std::ffi::OsString>>=OnceLock::new();
    static SEEN:OnceLock<Mutex<HashSet<&str>>>=OnceLock::new();
    if let Some(path)=LOG.get_or_init(||std::env::var_os("AST_WATCH")) {
        if SEEN.get_or_init(Default::default).lock().unwrap().insert(name) {
            writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"{} {}",name,std::env::var("AST_CASE").unwrap_or_default()).unwrap();
        }
    }
}
'''

def witnesses(watch):
    return dict(line.split(' ',1) for line in watch.read_text().splitlines())

def withhold(work,exe,observed):
    refused=[]
    for name in sorted(observed):
        path=work/'withheld.jsonl'
        path.unlink(missing_ok=True)
        proc=subprocess.run([exe],env=dict(os.environ,AST_SKIP=name,AST_FOCUS=observed[name],AST_TRACE=str(path)),
                            stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True)
        assert proc.returncode!=0 and f'withheld {name}\n' in proc.stderr,(name,proc.stderr[-800:])
        refused.append(name)
    return refused


def rust_fallbacks(work, args, more):
    """Compile the audit substitutions separately, keeping every sibling intact."""
    import shutil
    original=Path(os.environ['RUST_TREE'])/'apple/stamp/src'
    target=work/'fallback'
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(work/'overlay/apple/stamp/src',target)
    cases=[
        ('fs_confined.rs','pub fn dir_bytes','ast_sort_paths'),
        ('gesture.rs','pub fn needs_gesture_bridge','ast_bridge'),
        ('manifest_impact.rs','pub fn top_level','ast_impact/root'),
    ]
    results=[]
    for filename,start,missing in cases:
        path=target/filename
        before=path.read_text()
        source=(original/filename).read_text()
        if filename=='fs_confined.rs':
            # The reviewer's replacement still uses K for the directory
            # walk, raw entry order, slash conversion and total.
            body=before[before.index(start):].split('    let rows = ordered_with(')[0]
            sort=source[source.index('    files.sort_by('):source.index('    Ok((files.iter()')]
            body+='    let mut files = walk(dir, None, false)?;\n'+sort+'    let rows = files;\n'
            body+=before[before.index('    Ok((',before.index(start)):].rstrip()
        elif filename=='gesture.rs':
            body='use exact_plan::{BindingKind,EventKind};\n'+source[source.index(start):source.index('/// Gesture nodes')]
        else:
            # Avoid a name clash with the shared K lookup used by app and host.
            body=source[source.index('fn lookup('):source.index('pub fn app_key')].replace('lookup(', 'rust_lookup(')
        a=before.index(start)
        b=before.index('\n}',a)+2
        path.write_text(before[:a]+body+before[b:])
        lib=work/'libfallback.rlib'
        subprocess.run([*args,*more,target/'lib.rs','--crate-name','fallback','--crate-type=rlib','-o',lib],check=True)
        link=[f'exact_apple_stamp={lib}' if s.startswith('exact_apple_stamp=') else s for s in args]
        exe=work/'fallback-test'
        subprocess.run([*link,'-Aunused_imports','oracle/harvest.rs','-o',exe],check=True)
        watch=work/'fallback-observed.txt'
        trace=work/'fallback.jsonl'
        for p in [watch,trace]:
            p.unlink(missing_ok=True)
        output=subprocess.check_output([exe],text=True,env=dict(os.environ,AST_WATCH=str(watch),AST_TRACE=str(trace)))
        vectors=''.join(line[2:] for line in output.splitlines(keepends=True) if line.startswith('V\t'))
        assert vectors==(work/'vectors.tsv').read_text()
        assert trace.read_bytes()==(work/'trace.jsonl').read_bytes()
        calls=witnesses(watch)
        require(calls,entries()-{missing})
        try:
            require(calls,entries())
        except AssertionError as error:
            assert missing in str(error)
            results.append(dict(adapter=filename,refused=str(error)))
        else:
            raise AssertionError(f'accepted Rust fallback for {missing}')
        path.write_text(before)
    return results
