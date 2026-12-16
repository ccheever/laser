"""Supplement ordinary Cargo tests with per-case differential traces."""
from pathlib import Path
from collections import Counter
import hashlib
import re
import shutil

# Both builds have these boundaries. Record concrete, owned values,
# including entire event batches before the first admission attempt.
ports = {
    'session.rs': {
        'step':'ticks', 'run_until':'stop,max_ticks', 'admit_events':'events',
        'restore_checkpoint':'name', 'export_drive_bytes':'',
    },
    'session/observe.rs': {'observe':'mask,filter,view'},
    'stdio.rs': {
        'replay_capsule_bytes':'bytes','compare_capsule_bytes':'baseline,candidate',
        'export_capsule_bytes':'','verify_held_save':'held_save,step_ticks,actions,baseline_save',
        'save_bytes':'','pick_pixel':'x,y,view',
        'base64_encode':'input','base64_decode':'input',
    },
    'json.rs':{'handle_json_line':'line'}
}

def contract():
    return Counter(tuple(line.split()) for line in Path('oracle/bindings.tsv').read_text().splitlines())

def required():
    return {entry for _,entry in contract()}

def check_sites(src):
    expected=contract()
    actual=Counter((p.relative_to(src).as_posix(),entry)
                   for p in src.rglob('*.rs')
                   for entry in re.findall(r'pt::([a-z]\w+)\(',p.read_text()))
    assert expected and actual==expected, ("binding contract",expected-actual,actual-expected)
    return sum(actual.values())

def require_calls(expected, reached):
    missing=expected-set(reached)
    if missing:
        raise AssertionError("missing runtime K calls: " + ", ".join(sorted(missing)))

def quote_control(run,work,game,copy,env,src,artifacts):
    # Reproduce the audit bypass in a second build. Its bytes must match
    # stock and the same runtime gate must still reject the missing call.
    path=src/'json/encode.rs'
    stock=(game/'playtest/src/json/encode.rs').read_text()
    signature='pub(super) fn quote('
    start=stock.index(signature)
    quote=stock[start:stock.index('\n}',start)+2]
    prefix=path.read_text().split(signature)[0]
    path.write_text(prefix+'use std::fmt::Write as _;\n'+quote+'\n')
    trace=work/'cases-bypass'
    trace.mkdir()
    calls=work/'bypass.calls'
    run('cargo','test','--offline','--locked','-p','exact-game-playtest','--test','additional',
        cwd=copy,env=dict(env,PT_CASES=str(trace),PT_TRACE=str(calls)))
    case='supplemental_wire_cases'
    assert (trace/case).read_bytes()==(work/'cases-stock'/case).read_bytes()
    def entries(path):
        return {line.split()[1] for line in path.read_text().splitlines() if line.startswith(case+' ')}
    expected=entries(work/'mixed.extra.calls')
    assert 'pt_quote' in expected
    observed=entries(calls)
    try:
        require_calls(expected,observed)
    except AssertionError as exc:
        assert expected-observed=={'pt_quote'}, exc
        refused=str(exc)
    else:
        raise AssertionError('stock quote bypass passed')

    # Audit seed D keeps a real checked K call, then discards its bytes.
    from outputs import executables,try_output,require_outputs
    discard=quote.replace('{', """{
    let mut dst = vec![0; 6 * s.len() + 2];
    pt::pt_quote(s.as_bytes(), &mut dst).unwrap();""",1)
    path.write_text(prefix+'use std::fmt::Write as _;\n'+discard+'\n')
    check_sites(src)
    binary=executables(run,artifacts,copy,env)[case]
    reason=try_output(run,work,copy,env,binary,case,'pt_quote','discard')
    assert (work/'discard'/'pt_quote'/case/'changed').read_text()=='pt_quote'
    try:
        require_outputs({'pt_quote'},{'pt_quote':reason} if reason else {})
    except AssertionError as exc:
        return dict(stock_bytes_equal=True,refused=refused,discarded_output=str(exc))
    raise AssertionError('discarded quote output passed')

def instrument(src):
    for path, methods in ports.items():
        f=src/path
        text=f.read_text()
        for name, args in methods.items():
            pos=text.index('fn '+name)
            indent=re.match(' *',text[text.rfind('\n',0,pos)+1:])[0]
            a=text.index('{',pos)+1
            b=text.index('\n'+indent+'}',a)
            body=text[a:b]
            text=text[:a]+f"""
        crate::oracle_trace("{name}",&({args}));
        let value=(||{{{body}
        }})();
        crate::oracle_trace("{name}.result",&value);
        value"""+text[b:]
        f.write_text(text)
    with (src/'lib.rs').open('a') as out:
        out.write("""
fn oracle_trace(key:&str, data:&impl std::fmt::Debug){
    use std::io::Write;
    let thread=std::thread::current();
    let path=std::path::PathBuf::from(std::env::var_os("PT_CASES").unwrap())
        .join(thread.name().unwrap().replace("::","-"));
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    writeln!(f,"{key} {data:?}").unwrap();
}
""")

def compare(run, work, game, copy, env, cases, rejected, artifacts, rust_args):
    # This additional pass is independent of the preceding, uninstrumented
    # Cargo runs. Restore the exact integrated source tree afterwards.
    src=copy/'playtest/src'
    backup=work/'integrated-src'
    shutil.copytree(src,backup)
    extra=copy/'playtest/tests/additional.rs'
    fixture=(work/'game.rs').read_text().replace('use crate::{','use exact_game_playtest::{')
    extra.write_text(fixture+Path('oracle/additional.rs').read_text())
    for name,original in [('stock',game/'playtest/src'),('mixed',backup)]:
        trace=work/('cases-'+name)
        trace.mkdir()
        shutil.rmtree(src)
        shutil.copytree(original,src)
        instrument(src)
        run('cargo','test','--offline','--locked','-p','exact-game-playtest',
            cwd=copy,env=dict(env,PT_CASES=str(trace),PT_TRACE=str(work/(name+'.extra.calls'))))
    # Cover any remaining binding (e.g. hex_decode) in the extra paired pass.
    check_sites(backup)
    used=required()
    missing=used-rejected.keys()
    reached={line.split()[1] for line in (work/'mixed.extra.calls').read_text().splitlines()
             if line.startswith('supplemental_wire_cases ')}
    require_calls(used,rejected.keys() | reached)
    from outputs import executables,check_outputs
    binaries=executables(run,artifacts,copy,env)
    binary=binaries['supplemental_wire_cases']
    for fn in sorted(missing):
        failure=run(binary,'--exact','supplemental_wire_cases',cwd=copy/'playtest',
                    env=dict(env,PT_SKIP=fn,PT_TRACE=str(work/'skip.calls'),PT_CASES=str(work)),negative=True)
        assert 'test result: FAILED' in failure and 'Fail(4294967295)' in failure,(fn,failure[-1000:])
        rejected[fn]='supplemental_wire_cases'
    assert rejected.keys()==used
    rejected_outputs=check_outputs(run,work,game,env,backup,rust_args)
    control=quote_control(run,work,game,copy,env,src,artifacts)
    extra.unlink()
    shutil.rmtree(src)
    shutil.copytree(backup,src)
    stock=work/'cases-stock'
    mixed=work/'cases-mixed'
    result={}
    assert sorted(p.name for p in stock.iterdir())==sorted(p.name for p in mixed.iterdir())
    for path in sorted(stock.iterdir()):
        raw=path.read_bytes()
        observed=(mixed/path.name).read_bytes()
        if raw!=observed:
            i=next((i for i,(a,b) in enumerate(zip(raw,observed)) if a!=b),min(len(raw),len(observed)))
            raise AssertionError((path.name,i,raw[max(0,i-60):i+120],observed[max(0,i-60):i+120]))
        result[path.name]=dict(calls=raw.count(b'.result '),bytes=len(raw),
                               sha256=hashlib.sha256(raw).hexdigest())
    assert set(result)=={case.replace('::','-') for case in cases}|{'supplemental_wire_cases','provider_reset_and_sync'},result.keys()
    return result,control,rejected_outputs
