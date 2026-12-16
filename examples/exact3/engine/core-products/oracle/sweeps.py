"""Content-addressed mutation records for a single crate's K and replay suite."""
import hashlib

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def mutation_key(command, fast=''):
    paths=[root/'oracle'/name for name in ('checks.lsrk','vectors.lsrk','seeds.tsv','config.json')]
    # A separate cdylib links the session after replay. Its inputs
    # are hashed by session.py and never enter the mutation command.
    paths+=[p for p in (root/'vendor').rglob('*.lsrk') if 'session' not in p.relative_to(root).parts]
    paths+=[root/'port.lsrk']
    paths+=[root/(part+'.lsrk') for part in cfg['pre']]
    files={str(p.relative_to(root)):digest(p) for p in sorted(set(paths))}
    files['shared/seeds.py']=digest(here/'seeds.py')
    if fast: files['shared/'+runner]=digest(here/runner)
    return dict(compiler=env['K_PIN'],files=files,run=command,fast=fast)

def sweep(pre,body,checks,names):
    path=root/'sweep.json'
    seeds=root/'mutations.json'
    cached=json.loads(path.read_text()) if path.exists() else None
    if cached:
        key=cached['key']
        if (key==mutation_key(key['run'],key['fast']) and
            seeds.exists() and digest(seeds)==cached['witnesses']):
            print('verified sweep',key['compiler'],cached['result'],flush=True)
            ev['sweep']={'command':cached['command'],'compiler':key['compiler'],'cached':True}
            ev['mutations']=cached['result']
            assert re.search(r' 0 timed out, 0 SURVIVED',ev['mutations'])
            return
    source=work/'mutations'
    if source.exists(): shutil.rmtree(source)
    source.mkdir()
    (source/'port.lsrk').write_text(body)
    (work/'pre').write_text(pre)
    (work/'checks').write_text(checks)
    shutil.copyfile(here/runner,work/'wasm.cjs')
    flags=' '.join('--wasm-export laser_'+n for n in names)
    if runner=='jobs.cjs':flags+=' --wasm-export laser_cp_job'
    cat='cat "$PROBE/pre" port.lsrk "$PROBE/checks" > replay.lsrk && '
    fast=cat+'"$LASER" build replay.lsrk --target=wasm32 --lean '+flags+' -o tests.wasm && node "$PROBE/wasm.cjs" '+' '.join(names)
    cmd=cat+'"$LASER" test replay.lsrk --json'
    output=clean(run(2,'kmutate',source/'port.lsrk','--root',source,'--max','40','--jobs','2',
                     '--out','survivors.tsv','--fast',fast,'--run',cmd))
    command=ev['rungs']['2'][-1]['command']
    print(output,flush=True)
    ev['mutations']=output
    if not re.search(r' 0 timed out, 0 SURVIVED',output):
        raise SystemExit(output)
    print(run(2,sys.executable,here/'seeds.py',cwd=root),flush=True)
    data=dict(key=mutation_key(cmd,fast),result=output,command=command,
              witnesses=digest(seeds))
    path.write_text(json.dumps(data,indent=2)+'\n')
    ev['sweep']={'command':command,'compiler':env['K_PIN'],'cached':False}
