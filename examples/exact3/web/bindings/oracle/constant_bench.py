"""Time the original private function and actual linked adapter at opt-level 3."""
import json,os,platform,re,shlex,shutil,statistics,subprocess,sys
from pathlib import Path
from stage import work,rust
from integrate import build_adapter
from adapter.install import install
from control import clean

def measure(run,evidence):
    report=dict(workload='Literal initializer, derive with two fixed reads, interpolated text',
                commands=[],samples=[],host=platform.platform(),compiler_pin=evidence['compiler_pin'],
                rust_pin=evidence['rust_pin'],rustc=evidence['rustc'],sha256=evidence['rung1']['sha256'])
    build=build_adapter(report)
    tree=work/'timing'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    install(tree,rust)
    src=tree/'web/src'
    body=(src/'bindings.rs').read_text()
    def pick(key):
        start=body.index(key)
        return body[start:body.index('\n}',start)+2]
    slots=pick("fn changing_slots<'a>")+'\n'+pick('pub(crate) fn fixed_slot')
    (src/'bindings_candidate_slots.rs').write_text(slots)
    shutil.copyfile(src/'binding-constants.rs',src/'bindings_candidate_constants.rs')
    for name in ['expr.rs','binding-styles.rs','binding-members.rs','binding-stops.rs',
                 'binding-constants.rs','binding_elide.rs']:
        shutil.copyfile(rust/'web/src'/name,src/name)
    (src/'bindings.rs').write_text((rust/'web/src/bindings.rs').read_text()+
        '\n#[cfg(test)]\n#[path="constant-bench.rs"]\nmod timing;\n')
    shutil.copyfile('oracle/constant-bench.rs',src/'constant-bench.rs')
    binary=compile_driver(tree,build,report)
    sample_pairs(report,binary,'bindings::timing::compare_constant_batch',2048,3,'constant')

def compile_driver(tree,build,report):
    cmd=['cargo','test','--manifest-path',tree/'Cargo.toml','--offline','--locked','--release','--lib',
         '-p','exact-static-web','--no-run','--message-format=json']
    report['commands'].append(clean(shlex.join(list(map(str,cmd)))))
    print(report['commands'][-1],flush=True)
    log=work/'compilation.log'
    with log.open('w') as f:
        result=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=f,text=True,env=dict(os.environ,WEB_LIB_DIR=str(build)))
    output=result.stdout
    if result.returncode:
        for row in output.splitlines():
            if row.startswith('{'):
                msg=json.loads(row).get('message',{})
                if msg.get('level')=='error': print(msg['rendered'][:1200],flush=True)
        raise RuntimeError(log.read_text()[-1200:])
    messages=[json.loads(row) for row in output.splitlines() if row.startswith('{')]
    binaries=[m['executable'] for m in messages if m.get('executable') and m['target']['name']=='exact_static_web']
    if len(binaries)!=1: raise RuntimeError(str(binaries))
    return binaries[0]

def sample_pairs(report,binary,case,repeats,width,name,**extra):
    report['commands'].append(''.join(f'{key}={value} ' for key,value in extra.items())+'CONSTANT_SAMPLE={rust,k} CONSTANT_REPEATS='+str(repeats)+' $test_bin --exact '+case+' --nocapture')
    def sample(lang):
        env=dict(os.environ,CONSTANT_REPEATS=str(repeats),CONSTANT_SAMPLE=lang,**extra)
        reader,writer=os.pipe()
        pid=os.posix_spawn(binary,[binary,'--exact',case,'--nocapture'],env,
                           file_actions=[(os.POSIX_SPAWN_DUP2,writer,1)])
        os.close(writer)
        with os.fdopen(reader) as f: text=f.read()
        _,status,usage=os.wait4(pid,0)
        if status: raise RuntimeError(text[-900:])
        elapsed,digest,calls=map(int,re.search(r'CONSTANT_RESULT (\d+) (\d+) (\d+)',text).groups())
        rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
        return dict(elapsed_ns=elapsed,checksum=digest,calls=calls,peak_rss_bytes=rss)
    for n in range(10):
        pair={lang:sample(lang) for lang in (['rust','k'] if n%2==0 else ['k','rust'])}
        assert pair['k']['checksum']==pair['rust']['checksum'] and pair['k']['calls']==pair['rust']['calls']==repeats*width
        if n: report['samples'].append(pair)
    ratios=sorted(p['k']['elapsed_ns']/p['rust']['elapsed_ns'] for p in report['samples'])
    report['paired_ratio']=dict(low=ratios[1],median=ratios[4],high=ratios[7])
    report['medians']={key:{lang:statistics.median(p[lang][key] for p in report['samples'])
                           for lang in ('rust','k')} for key in ('elapsed_ns','peak_rss_bytes')}
    report['rust_rust_elapsed_ns']=[[sample('rust')['elapsed_ns'] for _ in range(2)] for _ in range(9)]
    print(report['medians'],report['paired_ratio'])
    Path(name+'-baseline.json').write_text(json.dumps(report,indent=2)+'\n')
