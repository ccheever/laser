"""Separate control build. Never install a fallback in the measured adapter."""
import os, re, subprocess
from pathlib import Path

# Alter a successful K result before its Rust consumer sees it. The second
# variant still calls K but returns the original Rust body at that exact point.
# In particular, do not perform a second dispatch or consume the queue twice.
faults={
    'cli_runtime_compile':'u32::MAX',
    'cli_runtime_preorder':'0i64',
    'cli_runtime_lookup':'2i64',
    'ct_checks_cycles':'0u64',
    'ce_dev_style_snapshot_map_back':'u32::MAX',
    'ce_dispatch_node_event':'1u32',
    'ce_drain_session_commands':'0u32',
    'ce_snapshot_named':'0u32',
    'ce_sample':'1u32',
}
files=['contract/cli/src/lib.rs','contract/types/src/checks.rs','kernel/style/src/style_tree.rs',
       'engine/core-engine/src/style_snapshot/mod.rs','engine/core-engine/src/style_snapshot/harness.rs',
       'engine/core-engine/src/origin_hooks.rs','engine/core-engine/src/viewport.rs','engine/core-plan/src/state/hooks.rs']
function=re.compile(r'^( *)(?:pub(?:\([^)]+\))? )?fn (\w+)\(',re.M)
calls=re.compile(r'\b(?:runtime_(?!graph::)\w+|cycles)::(\w+)|\b(decide)\(')

def body(source,fn):
    match=next(f for f in function.finditer(source) if f[2]==fn)
    a=source.index('{',match.end())+1
    return source[a:source.index('\n'+match[1]+'}',a)]

def inject(work):
    entries={}
    for file in files:
        path=work/'tree'/file
        stock=(Path(os.environ['RUST_TREE'])/file).read_text()
        src=path.read_text()
        seen=set()
        edits=[]
        for call in calls.finditer(src):
            if call[1]=='ce_dispatch_node_event':
                continue  # Local function binding, invoked below as decide().
            binding=call[1] or 'ce_dispatch_node_event'
            if binding not in faults:
                raise AssertionError((binding,file))
            fn=list(function.finditer(src,0,call.start()))[-1][2]
            name=fn+'-'+binding
            if name in seen: continue
            seen.add(name)
            assert name not in entries
            entries[name]=binding
            stop=src.index('.unwrap()',call.end())+len('.unwrap()')
            old=src[call.start():stop]
            # get_or_init keeps the ordinary path free of repeated env reads.
            new='''{
                let result = CALL;
                static MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
                match *MODE.get_or_init(|| {
                    if std::env::var("RC_CHALLENGE").as_deref()!=Ok("ENTRY") { 0 }
                    else if std::env::var_os("RC_STOCK").is_some() { 2 }
                    else { 1 }
                }) {
                    1 => DAMAGED,
                    2 => return { ORIGINAL },
                    _ => result,
                }
            }'''.replace('CALL',old).replace('ENTRY',name).replace('DAMAGED',faults[binding]).replace('ORIGINAL',body(stock,fn))
            edits.append((call.start(),stop,new))
        assert edits,file
        for a,b,new in reversed(edits):
            src=src[:a]+new+src[b:]
        if file.endswith('/checks.rs'):
            src+='\n'+stock[stock.index('fn calls_in('):stock.index('pub(super) use super::enums::accepts_expr;')]
        path.write_text(src)
    assert set(entries.values())==set(faults)
    return entries

def trace_challenge(work,opts,name,binding):
    # dispatch_event can recover a rejected node through its test-id route.
    # Compare the intermediate result before that fallback, even if every
    # final Rust assertion passed.
    expected=Path('oracle/vectors.jsonl').read_bytes()
    def trace(stock):
        target=work/(name+('-stock' if stock else '-fault')+'.trace')
        target.unlink(missing_ok=True)
        env=dict(opts,RC_CHALLENGE=name,TRACE=str(target))
        env.pop('RC_STOCK',None)
        if stock: env['RC_STOCK']='1'
        run=subprocess.run(['./harvest','--test-threads=1'],cwd=work,env=env,
                           stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        target.with_suffix('.log').write_bytes(run.stdout)
        assert run.returncode==0,(name,run.stdout[-500:])
        return target.read_bytes()
    wrong=trace(False)
    assert expected!=wrong,'ignored altered K result '+name
    assert trace(True)==expected,'stock trace changed '+name
    import json
    changes=[json.loads(a) for a,b in zip(expected.splitlines(),wrong.splitlines()) if a!=b]
    assert changes
    return dict(binding=binding,binary='harvest',witness=changes[0][0],changed_records=len(changes))

def verify(work,opts,focus,entries):
    refused={}
    for name,binding in entries.items():
        for binary in ['behavior','it']:
            command=[focus['_bins'][binary],'--exact','--test-threads=1',*focus['_groups'][binary]]
            def attempt(stock):
                env=dict(opts,RC_CHALLENGE=name)
                env.pop('RC_STOCK',None)
                if stock: env['RC_STOCK']='1'
                run=subprocess.run(command,env=env,cwd=work/'tree/contract/cli',
                                   stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                log=work/(name+'-'+binary+('-stock' if stock else '-fault')+'.log')
                log.write_text(run.stdout)
                return run
            wrong=attempt(False)
            if wrong.returncode==0: continue
            failed=re.findall(r'^test (\S+) \.\.\. FAILED$',wrong.stdout,re.M)
            assert failed,(name,wrong.stdout[-350:])
            bypass=attempt(True)
            assert bypass.returncode==0,(name,bypass.stdout[-500:])
            # A genuine consumer must detect the changed answer. The original
            # Rust replacement masks it, so that variant must fail this gate.
            assert set(failed)<=set(re.findall(r'^test (\S+) \.\.\. ok$',bypass.stdout,re.M))
            refused[name]=dict(binding=binding,binary=binary,witness=failed[0],failures=len(failed))
            print('Refused stock substitution',name,failed[0],flush=True)
            break
        else:
            refused[name]=trace_challenge(work,opts,name,binding)
            print('Refused stock substitution via trace',name,refused[name]['changed_records'],flush=True)
    assert set(refused)==set(entries)
    return refused
