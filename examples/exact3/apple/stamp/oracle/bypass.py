"""Observe completed foreign calls. In a fresh process withhold one at a time."""
import os,re,subprocess
from pathlib import Path

# Distinct adapter decisions can use the same foreign function. Select
# the route from its ABI arguments, independently of the adapter source.
ROUTES = {
    'ast_impact': ('scope', ['root','app','platform','ios']),
    'ast_io': ('(2 * write as usize + (state != 0) as usize)', ['read/start','read/next','write/start','write/next']),
    'ast_walk': ('(2 * copy as usize + (state != 0) as usize)', ['size/start','size/next','copy/start','copy/next']),
    'ast_event': ('done', ['start','done']),
    'ast_publication': ('(state >= 3)', ['stage','publish']),
    'ast_fonts': ('discovered', ['declared','discovered']),
    'ast_step': ('(if state == 0 {0} else if state == 10 {1} else {2})', ['start','cleanup','complete']),
    'ast_refusal': ('(!dst.is_empty())', ['size','write']),
}

# Some calls have identical ABI arguments and different jobs. Give each
# caller its own Rust binding to the *same* K symbol. Only the foreign
# return below records a hit. The inventory is independent of this list.
SITES = {
    'ast_impact_index': ('encode','decode'),
    'ast_choose': ('count','select'),
    'ast_matches': ('core','optional'),
    'ast_sort': ('entries','resources'),
}

def entries():
    return set(Path(__file__).with_name('runtime.txt').read_text().split())

def audit_callers(src):
    """Require deliberate handling of every repeated binding in the overlay."""
    from collections import Counter
    calls=Counter(name for path in src.rglob('*.rs')
                  for name in re.findall(r'\bast::(ast_\w+)',path.read_text()))
    # IO and walk split both the operation and first/subsequent requests.
    # The four lookup scopes are multiplexed by a single helper.
    expected=Counter({route.split('/')[0]:1 for route in entries()})
    for symbol,(_,labels) in ROUTES.items():
        expected[symbol]=len(labels)
    expected['ast_impact']=1
    expected['ast_io']=expected['ast_walk']=2
    for symbol,sites in SITES.items():
        del expected[symbol]
        for site in sites:
            expected[symbol+'_for_'+site]=1
    assert expected==calls,('review K call sites',expected-calls,calls-expected)
    return dict(bindings=len(calls),sites=sum(calls.values()),routes=len(entries()))

def require(observed, required):
    missing=required-set(observed)
    extra=set(observed)-required
    if missing or extra:
        raise AssertionError(f'missing K routes {sorted(missing)}, unexpected {sorted(extra)}')

def instrument(src):
    aliases={}
    for symbol,sites in SITES.items():
        binding,=re.findall(r'^pub fn '+symbol+r'\(.*?^\}',src,re.M|re.S)
        for site in sites:
            alias=symbol+'_for_'+site
            aliases[alias]=symbol+'/'+site
            src+='\n'+binding.replace('pub fn '+symbol+'(', 'pub fn '+alias+'(')+'\n'
    calls=[]
    def intercept(match):
        name=match[1]
        calls.append(name)
        route='"'+aliases.get(name,name)+'"'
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
    from controls import variants
    target,cases=variants(work)
    lib=work/'libfallback.rlib'
    subprocess.run([*args,*more,target/'lib.rs','--crate-name','fallback','--crate-type=rlib','-o',lib],check=True)
    link=[f'exact_apple_stamp={lib}' if s.startswith('exact_apple_stamp=') else s for s in args]
    exe=work/'fallback-test'
    subprocess.run([*link,'-Aunused_imports','oracle/harvest.rs','-o',exe],check=True)
    results=[]
    for filename,key,missing in cases:
        watch=work/'fallback-observed.txt'
        trace=work/'fallback.jsonl'
        for p in [watch,trace]:
            p.unlink(missing_ok=True)
        env=dict(os.environ,AST_WATCH=str(watch),AST_TRACE=str(trace),AST_REPLACE=key)
        output=subprocess.check_output([exe],text=True,env=env)
        vectors=''.join(line[2:] for line in output.splitlines(keepends=True) if line.startswith('V\t'))
        indices=''.join(line for line in output.splitlines(keepends=True) if line.startswith('INDEX\t'))
        assert vectors==(work/'vectors.tsv').read_text(),key
        assert trace.read_bytes()==(work/'trace.jsonl').read_bytes(),key
        assert indices==(work/'indices.txt').read_text(),key
        calls=witnesses(watch)
        required=entries()
        absent=required-set(calls)
        assert missing in absent and not set(calls)-required,(key,missing,absent)
        # The reviewer's isolated faults must preserve every sibling.
        if key.split('::')[1] in ('visit_u64','visit_bytes','relative_order','needs_gesture_bridge','top_level'):
            require(calls,required-{missing})
        try:
            require(calls,required)
        except AssertionError as error:
            assert missing in str(error)
            results.append(dict(adapter=filename,entry=key,refused=str(error)))
            print('refused',key,sorted(absent),flush=True)
        else:
            raise AssertionError(f'accepted Rust fallback for {key}')
    assert len(results)==len(cases)
    return results
