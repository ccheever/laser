import json, os, platform, shlex, shutil, subprocess, sys
from pathlib import Path
from stage import prepare
import vectors

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1]
report = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform(),
              rung1=dict(commands=[]), rung2=dict(commands=[]), rung3=dict(tests=0, status='pending'))
stage = report['rung1']


def clean(s):
    for key in ['TMPDIR','RUST_TREE','LASER','CARGO_TARGET_DIR','HOME']:
        if env.get(key):
            s=s.replace(env[key],'$'+key)
    return s


def run(*cmd, reject=False):
    label=clean(shlex.join(list(map(str,cmd))))
    print(label[:160],flush=True)
    stage['commands'].append(label)
    r=subprocess.run(cmd,capture_output=True,text=True)
    if bool(r.returncode)!=reject:
        raise RuntimeError(clean((r.stdout+r.stderr)[-2500:]))
    return r.stdout


def harvest():
    root=Path(env['RUST_TREE'])
    source=(root/'web/src/embed_build.rs').read_text()
    private=work/'tag.rs'
    private.write_text(source[source.index('pub fn valid_custom'):source.index('/// Build a self')])
    env['PRIVATE_TAG']=str(private)
    vectors.extract(work)
    run('rustc','oracle/bodies.rs','--edition=2021','-O','-o',work/'bodies')
    bodies=run(work/'bodies')
    if mode=='capture':
        Path('oracle/bodies.tsv').write_text(bodies)
    assert bodies==Path('oracle/bodies.tsv').read_text()
    libs=[]
    if mode not in ['slice','capture','bench']:
        log=run('cargo','build','--offline','--locked','--manifest-path',
                root/'Cargo.toml','-p','exact-static-web','--message-format=json')
        paths=set()
        for row in map(json.loads,log.splitlines()):
            for f in row.get('filenames',[]):
                if f.endswith(('.rlib','.dylib','.so')):
                    paths.add(Path(f).parent)
                    if row['target']['name']=='exact_static_web':
                        libs+=['--extern','exact_static_web='+f]
        assert libs
        libs+=['--cfg','link_web']
        for path in sorted(paths):
            libs+=['-L',path]
        stage['linked_web']=True
    run('rustc','oracle/harvest.rs','--edition=2021','-Cpanic=abort','-O',*libs,'-o',work/'harvest')
    rows=run(work/'harvest')
    if mode=='capture':
        Path('oracle/tags.tsv').write_text(rows)
    assert rows==Path('oracle/tags.tsv').read_text()


def lit(s):
    return 'b"'+''.join('\\x%02x'%c for c in s.encode())+'"'


def tests():
    rows=Path('oracle/tags.tsv').read_text().splitlines()
    stage['tags']=len(rows)
    return ''.join(f'\npub fn test_web_publication_tag_{i}() -> bool:\n\treturn web_valid_custom_element_tag({lit(tag)})=={ok}\n'
                   for i,(tag,ok) in enumerate(row.split('\t') for row in rows))


def replay(code, reject=False):
    src=work/'replay.lsrk'
    src.write_text(code)
    r=json.loads(run(laser,'test',src,'--json',reject=reject))
    if reject:
        assert not r['ok'] and r['failed']>0
    else:
        assert r['ok'] and r['passed']==code.count('pub fn test_web_')
        assert r['arms']==['native-o3','native-asan-ubsan','pilot']
        stage.update(passed=r['passed'],arms=r['arms'])
        print(r['passed'],'passed',flush=True)


def main():
    global stage
    src=work/'publication.lsrk'
    body=prepare(work)
    src.write_text(body)
    if mode=='mutation':
        replay(body+tests()+vectors.tests(stage))
        return
    report['rustc']=run('rustc','--version').strip()
    for target in ['native64','wasm32']:
        r=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert r['ok'] and r['lean_certify_ok'] and r['verification_mode']=='lean4'
        approved=r['lean_approved_sites']
        stage[target]=dict(approved=approved,residual=r['lean_total_sites']-approved)
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libpublication.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'publication.wasm')
    stage=report['rung2']
    if mode!='k':
        harvest()
    if mode!='k':
        env['BINDINGS']=str(work/'publication.rs')
        run('rustc','oracle/compare.rs','--edition=2021','-O','-L',work,'-lstatic=publication','-o',work/'compare')
        if mode=='bench':
            import resource
            samples=[list(map(int,line.split())) for line in run(work/'compare','bench').splitlines()]
            bench=dict(workload='tag validation 2000 batches', columns=['accepted','rust_ns','k_ns','rust_repeat_ns'],
                       samples=samples,maxrss_children_platform_units=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
            print(bench)
            Path('baseline.json').write_text(json.dumps(bench,indent=2)+'\n')
            return
        stage['generated_tags']=int(run(work/'compare'))
        assert stage['generated_tags']==1000000
    cases=tests()+vectors.tests(stage)
    replay(body+cases)
    for good,bad in [('tag.len<3','tag.len<2'),('font-face-src','font-face-xyz')]:
        assert body.count(good)==1
        replay(body.replace(good,bad)+cases,True)
        stage.setdefault('refused',[]).append(good)


try:
    main()
except Exception as exc:
    report['failure']=clean(repr(exc))
    raise
finally:
    if mode in ['slice','check','capture']:
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
