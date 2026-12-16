"""Generate a small, file-specific replay for the kmutate pass."""
from pathlib import Path
import csv, re, codecs, struct
import os,sys,hashlib,subprocess,shlex
from run import code,tests,root,here
from focus import focus
os.chdir(root)

def stage(name,out):
    original=(here.parent/(name+'.lsrk')).read_text()
    main=original
    main=re.sub('^from .* import .*$', '', main, flags=re.M)
    assembled=code()
    assert assembled.count(main)==1
    replay=(here/'replay.lsrk').read_text()
    selectors={
        'policy':([5,6,8,15], 'test_ks_pt_abi_guards'),
        'projection':([16,17], 'test_ks_pt_projection_refusal'),
        'offsets':([], 'test_ks_pt_offsets'),
        'controls':([5,6,7,8,12,15,19], 'test_ks_pt_choice test_ks_pt_abi_guards test_ks_pt_short_writes test_ks_pt_metric_limits'),
        'schema':([0,1,2,3,14], 'test_ks_pt_abi_guards test_ks_pt_short_writes'),
        'mono':([11], 'test_ks_pt_measure_guards test_ks_pt_zero_tie'),
        'props':([9,10,13], 'test_ks_pt_update_limits test_ks_pt_pool'),
        'fonts':([1,2,3,18], 'test_ks_pt_font_limits'),
        'named':([4], 'test_ks_pt_publication'),
        'values':([20,21,22], 'test_ks_pt_value_guards'),
        'edits':([4], 'test_ks_pt_resolve_minimum test_ks_pt_abi_guards')
    }
    kinds,extra=selectors[name]
    start=replay.index('\t\tif m==0:')
    stop=replay.index('\t\ti+=20',start)
    branches=re.split(r'(?m)(?=^\t\t(?:else )?if m==|^\t\telse if m<|^\t\telse if not ks_pt_test_mono)',replay[start:stop])
    live=[]
    for part in branches:
        if not part:continue
        cond=part.split(':',1)[0].strip().removeprefix('else ').removeprefix('if ')
        if cond.startswith('not ks_'):cond='m==11'
        # Match the first branch of the ordered dispatcher.
        op=re.fullmatch(r'm(==|<)([0-9]+)(?: or m==([0-9]+))?',cond)
        assert op,cond
        bound=int(op[2])
        selected=[m for m in kinds if (m<bound if op[1]=='<' else m==bound) or str(m)==op[3]]
        if selected:
            live.append(part)
            kinds=[m for m in kinds if m not in selected]
    assert not kinds
    if live:live[0]=live[0].replace('\t\telse if','\t\tif',1)
    replay=replay[:start]+''.join(live)
    replay+='\t\ti+=20+a+b+c+d\n\treturn true\n\n'+(here/'replay.lsrk').read_text()[stop:].split('return true\n',1)[1]
    fixture=tests()
    chunks=re.findall(r'ks_replay_properties_text\(b"([^"]+)"\)',fixture)
    filtered=[]
    for chunk in chunks:
        raw=codecs.escape_decode(chunk.encode())[0]
        while raw:
            m,a,b,c,d=struct.unpack_from('<5I',raw)
            end=20+a+b+c+4*d
            if m in selectors[name][0]:filtered.append(raw[:end])
            raw=raw[end:]
    joined=focus(assembled+replay,main,extra+(' ks_replay_properties_text' if live else ''))
    a,b=joined.split(main)
    for i in range(0,len(filtered),24):
        encoded=''.join('\\x%02x'%x for x in b''.join(filtered[i:i+24]))
        b+=f'\n@export_abi\nfn test_vector_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_properties_text(b"{encoded}")\n'
    out.mkdir(parents=True,exist_ok=True)
    (out/'prefix').write_text(a)
    (out/'suffix').write_text(b)
    (out/(name+'.lsrk')).write_text(main)
    return hashlib.sha256((a+main+b+os.environ['K_PIN']).encode()).hexdigest()


def command(name):
    init='if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi\n'
    cmd=f'cat prefix {name}.lsrk suffix > replay.lsrk && "$LASER" test replay.lsrk --json'
    return ['bash','-c',init+cmd]

def run_sweep(name,out):
    os.environ.setdefault("TMPDIR",str(out.parent))
    jobs=int(os.environ.get('KS_FAULT_JOBS','1'))
    assert 1<=jobs<=2
    path=out.parent/(name+'.tsv')
    path.unlink(missing_ok=True)
    proc=subprocess.run(['kmutate',name+'.lsrk','--root',out.resolve(),'--max','40','--jobs',str(jobs),
                         '--timeout','60','--run',shlex.join(command(name)),'--out',path.resolve()],cwd=out)
    assert proc.returncode in (0,1) and path.is_file()
    return counts(name,path)

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def counts(name,path):
    results=rows(path)
    documented={(r['file'],r['line'],r['change']) for r in rows(here.parent/'mutation-survivors.tsv') if r['reason']}
    assert 0<len(results)<=40
    for r in results:
        assert r['file']==name+'.lsrk' and r['result'] in ('refused','timeout','SURVIVED')
        if r['result']=='SURVIVED':
            assert (r['file'],r['line'],r['was']+' becomes '+r['became']) in documented,r
        if r['result']=='timeout':
            assert (name,r['line'],r['was'],r['became']) in [('edits','11','<','<='),('props','9','<','<=')],r
    return [len(results)]+[sum(r['result']==v for r in results) for v in ('refused','timeout','SURVIVED')]

def fingerprint(name,digest):
    # The first hash covers every byte kmutate compiles, including selected
    # vendor and shared declarations, fixtures and the lane compiler pin.
    # Also bind the command that reads them and the staging scripts.
    key=hashlib.sha256(shlex.join(command(name)).encode())
    for file in [here/'sweep.py',here/'run.py',here/'provider.py',root/'oracle/focus.py']:
        key.update(file.read_bytes())
    return [name+'.lsrk',digest,key.hexdigest()]

def material(name,out):
    body=''.join((out/f).read_text() for f in ('prefix',name+'.lsrk','suffix'))
    executable='\n'.join(line for line in body.splitlines() if line.strip() and not line.startswith('//'))
    return [hashlib.sha256((text+os.environ['K_PIN']).encode()).hexdigest() for text in (body,executable)]

def record(folder):
    # The runner can be interrupted. Reject any incomplete results or
    # recreated input whose stored digest differs from the original run.
    output=['file\treplay_sha256\trunner_sha256\tcode_sha256\tsource_sha256\tseeded\trefused\ttimeout\tequivalent']
    for file in (here.parent/'SOURCES.txt').read_text().splitlines():
        name=Path(file).stem
        out=folder/name
        raw,executable=material(name,out)
        assert raw==(out/'digest').read_text().strip()
        source=hashlib.sha256((out/file).read_bytes()).hexdigest()
        row=fingerprint(name,raw)+[executable,source]+counts(name,folder/(name+'.tsv'))
        output.append('\t'.join(map(str,row)))
    (here/'sweeps.tsv').write_text('\n'.join(output)+'\n')

def verify(work):
    data=rows(here/'sweeps.tsv')
    files=(here.parent/'SOURCES.txt').read_text().splitlines()
    assert [r['file'] for r in data]==files
    result={}
    for row in data:
        name=Path(row['file']).stem
        out=work/'sweeps'/name
        key=fingerprint(name,stage(name,out))
        source=hashlib.sha256((out/row['file']).read_bytes()).hexdigest()
        n=[int(row[k]) for k in ('seeded','refused','timeout','equivalent')]
        assert 0<n[0]<=40 and sum(n[1:])==n[0]
        if source!=row['source_sha256']:
            n=run_sweep(name,out)
            status='fresh'
        elif key==[row[k] for k in ('file','replay_sha256','runner_sha256')]:
            status='verified'
        else:
            # Follow the steering instruction to sweep only edited files.
            # A different linked fixture is never a cache hit.
            result[name]=dict(status='archived',replay_sha256=key[1],previous_sha256=row['replay_sha256'],
                              same_code=material(name,out)[1]==row['code_sha256'])
            continue
        result[name]=dict(status=status,replay_sha256=key[1],runner_sha256=key[2],
                          seeded=n[0],refused=n[1],timeout=n[2],equivalent=n[3])
    return result

if __name__=='__main__':
    if sys.argv[1]=='record':
        record(Path(os.environ['CARGO_TARGET_DIR'])/'sweep')
        sys.exit()
    name=sys.argv[1]
    out=Path(os.environ['CARGO_TARGET_DIR'])/'sweep'/name
    digest=stage(name,out)
    (out/"digest").write_text(digest+"\n")
    print(digest,flush=True)
    if len(sys.argv)>2:
        print(*fingerprint(name,digest),*run_sweep(name,out),sep='\t')
    else:
        subprocess.run(command(name),cwd=out,check=True)
