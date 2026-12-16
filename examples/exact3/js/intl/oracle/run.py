"""Regenerate all Rust answers and check the implementation under each backend."""
import hashlib
import json
import os
from pathlib import Path
from adapter.prepare import prepare
from adapter.faults import skips
from tzdata import database, subset
from mutate import FILES, combine
import platform
import re
import shlex
import shutil
import subprocess
import sys

if not __debug__:
    raise RuntimeError("checks require Python assertions")
root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'intl-check'
work.mkdir(parents=True,exist_ok=True)
# Staged examples have common Cargo names. Isolate their artifacts from
# other copies of the same packages in a shared parent target directory.
os.environ['CARGO_TARGET_DIR'] = str(work / 'cargo')
ref = work / 'ref'
laser = shutil.which(os.environ['LASER'])
def compiler_pin():
    pin = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    if os.environ.get('LASER_PIN', pin) != pin:
        raise ValueError('K_PIN and LASER_PIN disagree')
    return pin

def rust_pin():
    if 'EXACT3_PIN' in os.environ:
        return os.environ['EXACT3_PIN']
    return subprocess.check_output(['git','-C',str(tree),'rev-parse','HEAD'],text=True).strip()

tree = Path(os.environ.get('RUST_TREE','')).resolve()
evidence = dict(host=platform.platform(), compiler_pin=compiler_pin(), entry='./check.sh')
snapshots = sorted(p for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
evidence['base'] = {}
for path in sorted(Path('vendor/base').glob('*.lsrk')):
    matches = [p.name for p in snapshots if (p/path.name).is_file()
               and (p/path.name).read_bytes() == path.read_bytes()]
    if not matches or matches[-1] != snapshots[-1].name:
        raise ValueError(f'{path} must match base {snapshots[-1].name} (matched {matches})')
    print(path, 'base', matches[-1], flush=True)
    evidence['base'][path.name] = matches[-1]
cargo = ['--offline','--locked','--release']
log = evidence['setup'] = []

def run(*args, mutant=False, **kw):
    cmd = shlex.join(list(map(str,args))).replace(str(work),'$WORK').replace(laser,'$LASER')
    log.append(cmd)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, **kw)
    if bool(p.returncode) != mutant:
        raise RuntimeError(cmd+'\n'+p.stdout+p.stderr)
    if mutant and not p.stdout.strip():
        raise RuntimeError(cmd+' returned no test report\n'+p.stderr)
    return p.stdout

def ktest(path, mutant=False):
    """Run laser test with the JSON v2 report (compiler update 7).

    Require the one named entry, complete, with every test run. A clean
    run needs exit 0, ok and no failure; a mutant needs exit 1 and a
    failed test, not a rejected or invalidated entry. An invalidated
    entry (native timeout) is rerun, never counted.
    """
    args = [laser,'test',str(path),'--json','--native-timeout-ms','3600000']
    cmd = shlex.join(args).replace(str(work),'$WORK').replace(laser,'$LASER')
    for _ in range(3):
        log.append(cmd)
        p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            report = json.loads(p.stdout)
        except ValueError:
            raise RuntimeError(cmd+'\n'+p.stdout+p.stderr)
        entries = report.get('entries') or []
        if not any(e['status']=='invalidated' for e in entries):
            break
    else:
        raise RuntimeError(cmd+' stayed invalidated\n'+p.stdout+p.stderr)
    problem = None
    if report.get('test_report_version')!=2:
        problem = 'expected test_report_version 2'
    elif [e['path'] for e in entries]!=[str(path)] or report.get('entry_errors'):
        problem = 'entries do not hold exactly the named path'
    elif any(e['status']!='complete' or e['error'] for e in entries):
        problem = 'an entry is not complete'
    elif any(t['status'] not in ('passed','failed') for e in entries for t in e['tests']):
        problem = 'a test did not run'
    elif mutant and not (p.returncode==1 and not report['ok'] and report['failed']>0):
        problem = 'the mutant passed'
    elif not mutant and not (p.returncode==0 and report['ok'] and report['failed']==0
                             and all(t['status']=='passed' for e in entries for t in e['tests'])):
        problem = 'tests failed'
    if problem:
        raise RuntimeError(cmd+': '+problem+'\n'+p.stdout+p.stderr)
    return report

evidence['rustc'] = run('rustc','--version').strip()
evidence['laser_sha256'] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()

def compare_vectors(path, text):
    # Keep the oracle output available even when the comparison fails.
    generated = work / path
    generated.parent.mkdir(parents=True, exist_ok=True)
    generated.write_bytes(text.encode())
    if generated.read_bytes() != Path(path).read_bytes():
        raise ValueError(f'Rust output differs from {path}. Inspect {generated}')
    return Path(path).read_text()

def stage(path):
    path.mkdir(exist_ok=True)
    for item in ['Cargo.toml','Cargo.lock']:
        shutil.copy('oracle/'+item,path)
    for name in ['intl','intl-collator']:
        if (path/name).exists():
            shutil.rmtree(path/name)
        shutil.copytree(tree/'js'/name,path/name,copy_function=shutil.copy)

def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

def build(src):
    run(laser,'build',src,'--lean','--release','--target=native64','--emit-abi',work,
        '--static-lib',work/('lib'+src.stem+'_k.a'))

def proof(src, target):
    stats = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert stats['ok'] and stats['lean_certify_ok']
    a = stats['lean_approved_sites']
    return dict(approved=a,residual=stats['lean_total_sites']-a)

def reachable(code,target):
    # Retain each transitively referenced definition verbatim, together
    # with the types and constants. Omit the built-in zone table only
    # when the selected tests cannot reach it.
    pat=re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*')
    bodies={m[1]:m[0] for m in pat.finditer(code)}
    def calls(text): return set(re.findall(r'\b((?:intl|base)_\w+)\(',text))
    needed=set()
    queue=list(calls(target))
    while queue:
        fn=queue.pop()
        if fn in needed: continue
        needed.add(fn)
        queue.extend(calls(bodies[fn]))
    focused=pat.sub(lambda m: m[0] if m[1] in needed else '',code)
    if focused.count('INTL_ZONES')==1 and 'INTL_ZONES' not in target:
        focused=re.sub(r'(?m)^const INTL_ZONES:.*$', '', focused)
    return focused

def replay(name, code, vectors):
    global log
    row = evidence[name] = dict(source_sha256=digest(code))
    log = row['rung1'] = []
    src = work/(name+'.lsrk')
    src.write_text(code)
    row['native64'] = proof(src,'native64')
    build(src)
    log = row['rung2'] = []
    src = work/(name+'_test.lsrk')
    src.write_text(code+vectors)
    tests = ktest(src)
    assert tests['passed']==vectors.count('pub fn test_intl_')
    assert set(tests['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    row.update(tests=tests['passed'],arms=tests['arms'],vectors_sha256=digest(vectors),
               assertions=vectors.count('return false'),rejected=[])
    print(name,tests['passed'],'tests on three arms',row['native64'],flush=True)
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        module,old,new = line.split('\t')
        if module!=name: continue
        assert code.count(old)==1, (line,code.count(old))
        path = work/(name+'_bad.lsrk')
        # Run each mutation against the matching group. The unchanged
        # implementation always replays every group above.
        target=vectors
        if name=='format':
            if old in Path('case.lsrk').read_text() or 'ids[0]' in old:
                group='case'
            elif old in Path('calendars.lsrk').read_text():
                group='calendar'
            elif old in Path('date.lsrk').read_text() or old in Path('zone.lsrk').read_text():
                group='dates'
            elif old in Path('cache.lsrk').read_text() or 'ext!=120' in old or 'seen[e.id]' in old:
                group='cache'
            elif old in Path('locale.lsrk').read_text():
                group='locales'
            else:
                group='plural|list|number|relative|money|compact|french'
            preamble=Path('oracle/boundaries.lsrk').read_text().split('@export_abi')[0]
            assert vectors.count(preamble)==1
            bodies=vectors.replace(preamble,'',1).split('@export_abi')[1:]
            target=''.join('\n@export_abi'+body for body in bodies
                           if re.match(r'\s*pub fn test_intl_('+group+r')(_|\()',body))
            assert target,group
            target=preamble+target
            declarations=re.findall(r'(?m)^(?:pub )?(?:const|fn) (\w+)',target)
            assert len(declarations)==len(set(declarations))
        focused=reachable(code,target)
        assert focused.count(old)==1,line
        path.write_text(focused.replace(old,new,1)+target)
        try:
            ktest(path, mutant=True)
        except RuntimeError as e:
            raise RuntimeError(line+'\n'+str(e))
        row['rejected'].append([old,new])
    assert row['rejected']
    log = row['wasm_commands'] = []
    row['wasm32'] = proof(src,'wasm32')
    wasm = work/(name+'.wasm')
    run(laser,'build',src,'--lean','--release','--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',wasm)
    n = int(run('node','oracle/wasm.js',wasm).split()[-1])
    assert n==tests['passed']
    row['wasm32']['passed'] = n
    print(len(row['rejected']),'mutants rejected, Wasm passed',n,flush=True)

def pack():
    global log
    log=evidence['pack']=[]
    data=work/'data'
    stage(data)
    if (data/'intl-pack').exists():
        shutil.rmtree(data/'intl-pack')
    shutil.copytree(tree/'js/intl-pack',data/'intl-pack',copy_function=shutil.copy)
    for item in ['Cargo.toml','Cargo.lock']:
        shutil.copy('oracle/pack/'+item,data)
    folder=data/'intl-pack/examples'
    folder.mkdir()
    shutil.copy('oracle/pack/render.rs',folder)
    shutil.copytree('oracle/pack/render_parts',folder/'render_parts',copy_function=shutil.copy)
    db=database()
    evidence['tzdata']=dict(version='0.10.4',names=int.from_bytes(db[:4],'little'),
                             sha256=hashlib.sha256(db).hexdigest())
    (data/'utc.bin').write_bytes(subset(db,{b'UTC'}))
    (data/'tiny.bin').write_bytes(subset(db,{b'UTC',b'America/Los_Angeles',b'Asia/Kolkata'}))
    (data/'paris.bin').write_bytes(subset(db,{b'UTC',b'Europe/Paris'}))
    (data/'zones.bin').write_bytes(subset(db,{b'UTC',b'Europe/London',b'Etc/GMT',b'Etc/GMT-1',b'Etc/GMT-3',b'Etc/GMT-14',
                                             b'Etc/GMT+1',b'Etc/GMT+5',b'Etc/GMT+12',b'Asia/Kathmandu'}))
    vectors=run('cargo','run',*cargo,'--manifest-path',data/'Cargo.toml','--example','render',cwd=data)
    vectors=compare_vectors('oracle/pack/vectors.txt',vectors)
    evidence['calendars_sha256']=hashlib.sha256((data/'calendars.bin').read_bytes()).hexdigest()
    evidence['asset_sha256']=hashlib.sha256((data/'pruned.bin').read_bytes()).hexdigest()
    replay('format',joined(FILES),vectors+Path('oracle/boundaries.lsrk').read_text())

def joined(names):
    code=combine(names)
    definitions=re.findall(r'^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)',code,re.M)
    assert len(definitions)==len(set(definitions))
    missing=set(re.findall(r'\b(intl_\w+)\(',code))-set(definitions)
    assert not missing,missing
    return code

def example(path, name):
    messages=run('cargo','build',*cargo,'--message-format=json','--manifest-path',
                 path/'Cargo.toml','--example',name,env=dict(os.environ,INTL_WORK=str(work)))
    binary, = (msg['executable'] for msg in map(json.loads, messages.splitlines())
               if msg['reason']=='compiler-artifact' and msg['target']['name']==name and msg.get('executable'))
    # Cargo may publish the next example to the same output path.
    return shutil.copy(binary, work/(path.name+'-'+name))

def domain():
    from itertools import zip_longest
    from struct import unpack_from
    db=database()
    zones=[]
    for i in range(unpack_from('<I',db)[0]):
        p,n=unpack_from('<II',db,4+16*i)
        zones.append(db[p:p+n])
    assert len(zones)==len(set(zones))==597
    (work/'data/zones.txt').write_bytes(b'\n'.join(zones))
    # Spool each stream so a failing call retains its input and both
    # answers, including full errors, without a large in-memory capture.
    paths=[]
    for path in [ref,integrated]:
        shutil.copy('oracle/domain.rs',path/'intl/examples')
        exe=example(path,'domain')
        out=work/(path.name+'.domain')
        log.append(f'INTL_WORK=$WORK $WORK/{path.name}-domain all > $WORK/{out.name}')
        with out.open('wb') as results:
            subprocess.run([exe,'all'],env=dict(os.environ,INTL_WORK=str(work)),
                           stdout=results,check=True)
        paths.append(out)
    counts={}
    h=hashlib.sha256()
    with paths[0].open('rb') as left, paths[1].open('rb') as right:
        for i,(a,b) in enumerate(zip_longest(left,right),1):
            if a!=b:
                raise AssertionError(f'public domain line {i} Rust {a!r} K {b!r}')
            h.update(a)
            kind,label,*_=a.split(maxsplit=2)
            if kind==b'asset':
                asset=label.strip().decode()
                counts[asset]=dict(date=0,number=0,fallback=0)
            else:
                counts[asset][kind.decode()]+=1
    for asset,n in [('pruned.bin',150000),('calendars.bin',50000)]:
        assert min(counts[asset]['date'],counts[asset]['number'])>=n
    assert counts['pruned.bin']['fallback']>190000
    evidence['domain']=dict(seed='c6af785ed67231a3',zones=len(zones),calls=counts,sha256=h.hexdigest())
    print('Public domain comparisons',evidence['domain'],flush=True)

def grammar():
    binaries=[]
    for path,helpers in [(ref,'keys-ref'),(integrated,'keys-k')]:
        folder=path/'intl/examples'
        folder.mkdir(exist_ok=True)
        (folder/'grammar.rs').write_text(Path('oracle/grammar.rs').read_text()+'\n'+
                                         Path('oracle/'+helpers+'.rs').read_text())
        binaries.append(example(path,'grammar'))
    env=dict(os.environ,INTL_ASSET=str(work/'data/pruned.bin'))
    log.append('INTL_ASSET=$WORK/data/pruned.bin $WORK/ref-grammar | $WORK/integrated-grammar compare')
    with subprocess.Popen([binaries[0]],env=env,stdout=subprocess.PIPE) as reference:
        result=subprocess.run([binaries[1],'compare'],env=env,stdin=reference.stdout,
                              stdout=subprocess.PIPE,text=True)
        reference.stdout.close()
        result.check_returncode()
        if reference.wait()!=0:
            raise RuntimeError('reference grammar generator failed')
    count,valid,accepted,opened=map(int,result.stdout.split())
    if count<1_000_000 or not 0<valid<count or not 0<opened<accepted<count:
        raise RuntimeError('missing grammar comparisons')
    evidence['grammar']=dict(seed='7259e1c319d6f50a',locale=count,valid=valid,from_bytes=count,
                             from_postcard=count,decoded=accepted,opened=opened)
    print('Generated comparisons',evidence['grammar'],flush=True)

def providers(cases=1_000_000, faults=None):
    """Mutate the real assets into provider blobs and compare every answer.

    Each blob opens through PostcardBlobProvider and IntlCatalogue in Rust
    and through the K adapter; Ok, refusal text, panics and the formatted
    calls must agree line for line. With faults, the same comparison runs
    against the adapter copy whose from_postcard skips K, and must fail.
    """
    env=dict(os.environ,INTL_DATA=str(work/'data'),INTL_CASES=str(cases))
    binaries=[]
    for path in [ref,faults or integrated]:
        shutil.copy('oracle/providers.rs',path/'intl/examples')
        binaries.append(example(path,'providers'))
    skip={} if faults is None else dict(INTL_SKIP='from_postcard')
    log.append(f'INTL_DATA=$WORK/data INTL_CASES={cases} $WORK/ref-providers | '
               f'{"INTL_SKIP=from_postcard " if skip else ""}INTL_DATA=$WORK/data INTL_CASES={cases} '
               f'$WORK/{Path(binaries[1]).name} compare')
    with subprocess.Popen([binaries[0]],env=env,stdout=subprocess.PIPE) as reference:
        result=subprocess.run([binaries[1],'compare'],env=dict(env,**skip),stdin=reference.stdout,
                              stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        reference.stdout.close()
        if reference.wait()!=0:
            raise RuntimeError('reference provider generator failed')
    if faults is not None:
        count,decoded,opened,differ=map(int,result.stdout.split())
        if result.returncode!=1 or differ==0:
            raise RuntimeError('provider comparison passed with K skipped')
        return dict(cases=count,differ=differ)
    (work/'providers.err').write_text(result.stderr)
    if result.returncode!=0:
        raise RuntimeError('provider answers differ; see '+str(work/'providers.err')+'\n'+result.stderr[-4000:])
    count,decoded,opened,differ=map(int,result.stdout.split())
    if count!=cases or differ or not 0<opened<decoded<count:
        raise RuntimeError('missing provider comparisons '+result.stdout)
    classes=dict(re.findall(r'(?m)^open class +(\d+) (.*)$',result.stderr))
    evidence['providers']=dict(seed='b10b5eed0006c0de',cases=count,from_bytes_ok=decoded,
                               opened=opened,differ=differ,open_classes={v:int(k) for k,v in classes.items()})
    print('Provider comparisons',evidence['providers'],flush=True)

def corpus():
    """Replay the committed provider cases: Rust must still give the
    committed answers, and K must match them. Each case is the first
    blob in the default stream on which a seeded K fault differs."""
    lines=Path('oracle/provider-cases.txt').read_text()
    listing=work/'provider-cases.list'
    listing.write_text('\n'.join(l.split(' ',1)[0] for l in lines.splitlines())+'\n')
    env=dict(os.environ,INTL_DATA=str(work/'data'),INTL_LIST=str(listing))
    rust=subprocess.run([str(work/'ref-providers')],env=env,stdout=subprocess.PIPE,text=True,check=True).stdout
    if rust!=lines:
        raise RuntimeError('committed provider cases no longer match Rust')
    log.append('INTL_LIST=$WORK/provider-cases.list $WORK/integrated-providers compare < oracle/provider-cases.txt')
    result=subprocess.run([str(work/'integrated-providers'),'compare'],env=env,input=lines,
                          stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if result.returncode!=0:
        raise RuntimeError('provider cases differ\n'+result.stderr[-4000:])
    count=len(lines.splitlines())
    evidence['providers']['corpus']=dict(cases=count,sha256=hashlib.sha256(lines.encode()).hexdigest())
    print('Provider corpus',count,'cases match',flush=True)

if sys.argv[1:]==['k']:
    src=work/'format.lsrk'
    src.write_text(joined(FILES))
    build(src)
    run(laser,'build',src,'--lean','--release','--target=wasm32',
        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',work/'format.wasm')
    print('Built native and Wasm in',work)
    sys.exit()
evidence['rust_pin']=rust_pin()
if sys.argv[1:]==['format']:
    pack()
    (work/'format.json').write_text(json.dumps(evidence,indent=2)+'\n')
    sys.exit()

stage(ref)
examples = ref/'intl/examples'
examples.mkdir()
if sys.argv[1:]==['bench']:
    src=work/'catalogue.lsrk'
    src.write_text(joined('vendor/base/fields vendor/base/number catalogue'))
    build(src)
    (examples/'bench.rs').write_text((ref/'intl/src/catalogue.rs').read_text()+
                                    '\n'+Path('oracle/bench.rs').read_text())
    messages=run('cargo','rustc',*cargo,'--message-format=json','--manifest-path',ref/'intl/Cargo.toml','--example','bench',
        '--','-Lnative='+str(work),'-lstatic=catalogue_k',
        env=dict(os.environ,INTL_BINDINGS=str(work/'catalogue.rs')))
    # Measure just the benchmark process on both Linux and macOS.
    artifacts = [json.loads(line) for line in messages.splitlines()]
    bench, = (entry['executable'] for entry in artifacts
              if entry['reason']=='compiler-artifact' and entry['target']['name']=='bench'
              and entry.get('executable'))
    launcher = work/'measure'
    run('clang','-O2','-Wall','-Wextra','oracle/measure.c','-o',launcher)
    print(run(launcher,bench),end='')
    sys.exit()
(examples/'vectors.rs').write_text((ref/'intl/src/catalogue.rs').read_text()+
                                  '\n'+Path('oracle/vectors.rs').read_text()+Path('oracle/blob.rs').read_text())
vectors = run('cargo','run',*cargo,'--manifest-path',ref/'Cargo.toml','--example','vectors')
vectors=compare_vectors('oracle/vectors.txt',vectors)
vectors,blobs=vectors.split('// blob\n')
replay('blob',joined('vendor/base/text vendor/base/codec blob fallback load'),blobs)
replay('catalogue',joined('vendor/base/fields vendor/base/number catalogue'),vectors)
pack()
log=evidence['rung3']=[]
integrated=work/'integrated'
stage(integrated)
prepare(integrated)
shutil.copy('oracle/adapter/Cargo.lock',integrated)
for package in ['intl','intl-collator']:
    raw=tree/'js'/package/'src/lib.rs'
    assert raw.read_bytes()==(integrated/package/'src/lib.rs').read_bytes()
for label,path in [('reference',ref),('integrated',integrated)]:
    cases=[]
    evidence[label]={}
    for package,source in [('catalogue','intl'),('collator','intl-collator')]:
        out=run('cargo','test',*cargo,'--manifest-path',path/'Cargo.toml',
                '-p','exact-js-intl-'+package,env=dict(os.environ,INTL_WORK=str(work)))
        passed=re.findall(r'(?m)^test (\S+) \.\.\. ok$',out)
        expected=[name for file in (tree/'js'/source/'src').rglob('*.rs')
                  for name in re.findall(r'#\[test\]\s+fn (\w+)',file.read_text())]
        assert passed and sorted(expected)==sorted(name.split('::')[-1] for name in passed),out
        evidence[label][package]=len(passed)
        cases.extend(passed)
    evidence[label]['cases']=sorted(cases)
    print(label,sorted(cases),flush=True)
    folder=path/'intl/examples'
    folder.mkdir(exist_ok=True)
    shutil.copy('oracle/probe.rs',folder)
    output=run('cargo','run',*cargo,'--manifest-path',path/'Cargo.toml','--example','probe',
               env=dict(os.environ,INTL_WORK=str(work),INTL_ASSET=str(work/'data/pruned.bin')))
    (work/(label+'.txt')).write_text(output)
    evidence[label]['public_lines']=len(output.splitlines())
    evidence[label]['public_sha256']=digest(output)
    assert 'Jan 1, mcmlxx' in output and 'roman 95617584000000 ' in output
    if label=='reference': reference_output=output
    else: assert output==reference_output, 'compare reference.txt and integrated.txt in '+str(work)
    print(label,len(output.splitlines()),'public results')
    shutil.copy('oracle/calendars.rs',folder)
    dates=run('cargo','run',*cargo,'--manifest-path',path/'Cargo.toml','--example','calendars',
              env=dict(os.environ,INTL_WORK=str(work),INTL_ASSET=str(work/'data/calendars.bin')))
    (work/(label+'_dates.txt')).write_text(dates)
    evidence[label]['calendar_lines']=len(dates.splitlines())
    evidence[label]['calendar_sha256']=digest(dates)
    assert dates.strip() and 'Err(' not in dates
    if label=='reference': reference_dates=dates
    else: assert dates==reference_dates
    print(label,len(dates.splitlines()),'calendar results')
assert evidence['reference']==evidence['integrated']
log=evidence['generated_commands']=[]
domain()
grammar()
log=evidence['skip_commands']=[]
evidence['adapter_rejected']=skips(work,integrated,example,reference_output,log)
log=evidence['provider_commands']=[]
providers()
corpus()
evidence['providers']['skipped_k']=providers(cases=20000,faults=work/'faults')
assert evidence['compiler_pin']==compiler_pin()
assert evidence['laser_sha256']==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
report=work/'evidence.json'
report.write_text(json.dumps(evidence,indent=2)+'\n')
print('Evidence written to',report)
