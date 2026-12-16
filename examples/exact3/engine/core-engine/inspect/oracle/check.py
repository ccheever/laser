import os, sys, json, shutil, subprocess, re, platform, hashlib
from pathlib import Path as P
import replay, integration

work=P(os.environ['TMPDIR'])
rust=P(os.environ['RUST_TREE'])
package=P('engine/core-engine')
laser=os.environ['LASER']
evidence=dict(exact3=os.environ.get('EXACT3_PIN'),compiler=None,host=platform.platform(),rungs={})
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
stage={}
def run(*cmd,cwd=None,fail=False):
    cmd=list(map(str,cmd))
    name=' '.join(cmd).replace(laser,'laser').replace(str(work),'$TMPDIR').replace(str(rust),'$RUST_TREE').replace(str(work.parent),'$TARGET')
    if cmd[:2]==['rustc','--edition=2021'] and 'parser.rs' in cmd:
        name='rustc --edition=2021 -O parser.rs -L abi -lstatic=inspect '+str(cmd.count('-L')-1)+' Cargo dependency directories --extern serde_json --extern exact_num --extern exact_plan'
    print(name,flush=True)
    env=os.environ.copy()
    if cmd[:2]==[laser,'test'] and sys.platform=='linux':
        env['CCC_OVERRIDE_OPTIONS']='#x-fuse-ld=lld'
    result=subprocess.run(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    stage.setdefault('commands',[]).append([name,result.returncode])
    if fail:
        assert result.returncode and 'FAIL test_ce_' in result.stdout,result.stdout[-1500:]
    elif result.returncode:
        raise RuntimeError(result.stdout[-3000:])
    return result.stdout

def sources(files=None):
    if files is None: files=P("join.list").read_text().splitlines()
    body=re.sub(r'^from .*$', '', '\n'.join(P(p).read_text() for p in ['../types.lsrk']+files),flags=re.M)+'\n'
    if set(files)&{"subjects.lsrk","loans.lsrk","styles.lsrk"}:
        from providers import providers
        body=providers()+body
    return re.sub(r'^(  )+',lambda m:'\t'*(len(m[0])//2),body,flags=re.M)

def harvest():
    source=(rust/package/'src/development/mod.rs').read_text()
    place=source[source.index('pub struct Place'):source.index('/// A presented mount')]
    if mode=='bench':
        (work/'bench.rs').write_text(place+P('oracle/bench.rs').read_text())
        shutil.copy('oracle/vectors.tsv',work)
        run('rustc','--edition=2021','-O','bench.rs','-L','abi','-lstatic=inspect',cwd=work)
        code='import resource,subprocess,sys;subprocess.run(["./bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,"bytes" if sys.platform=="darwin" else "KiB")'
        print(run(sys.executable,'-c',code,cwd=work))
        return
    (work/'places.rs').write_text(place+P('oracle/places.rs').read_text()+'fn main(){places()}')
    run('rustc','--edition=2021','-O','places.rs',cwd=work)
    values=run(work/'places')
    shutil.copy(rust/package/'src/canonical.rs',work)
    shutil.copy('oracle/boundary.rs',work)
    for flags in [[],['--cfg','exact_native']]:
        run('rustc','--edition=2021','-O','boundary.rs',*flags,cwd=work)
        values+=run(work/'boundary')
    path=P('oracle/vectors.tsv')
    if mode=='record': path.write_text(values)
    assert values==path.read_text()
    stage['vectors']=len(values.splitlines())

def entries(root):
    types=(root/'shared.lsrk').read_text()
    rows=(root/'shared/development.lsrk').read_text()
    records=[]
    for name in ['CliDevelopmentLocation','CliDevelopmentTable']:
        start=types.index('pub record '+name+':')
        records.append(types[start:types.index('\n\n',start)])
    return '\n\n'.join(records)+rows[rows.index('\n\n'):].replace('pub fn ', 'fn ')

def main():
    global stage
    stage=evidence['rungs'][1]={}
    evidence['rustc']=run('rustc','--version').strip()
    assert evidence['rustc'].startswith('rustc 1.100.1 ')
    evidence['compiler']=re.search(r'git=([0-9a-f]{40})',run(laser,'--version'))[1]
    if 'K_PIN' in os.environ: assert os.environ['K_PIN']==evidence['compiler']
    latest=max(p for p in P('../../../base/snapshot').iterdir() if p.name.isdigit())
    for file in P('vendor/base').rglob('*.lsrk'):
        assert file.read_bytes()==(latest/file.name).read_bytes()
        print(file,'matches',latest)
    for file in P('vendor/num').glob('*.lsrk'):
        assert file.read_bytes()==(P('../snapshot/vendor/num')/file.name).read_bytes()
    for file in P("vendor/observe").glob("*.lsrk"):
        original=P("../../../plan/observe")/file.name
        if original.exists(): assert file.read_bytes()==original.read_bytes()
    loc=P("../../../contract/cli/locations")
    if loc.exists():
        assert entries(loc.parent)==P('support/entries.lsrk').read_text()
        for name in ['digest.lsrk','map/table.lsrk']:
            assert (loc/name).read_bytes()==(P("vendor/locations")/P(name).name).read_bytes()
        for name,fn in [('encode','cli_loc_copy'),('declarations','cli_loc_raw')]:
            code=(loc/'map'/(name+'.lsrk')).read_text()
            start=code.index('fn '+fn+'(')
            assert code[start:code.index('\n\n',start)] in P('support/location.lsrk').read_text()
    base=(latest/'json.lsrk').read_text()
    assert P('support/unquote.lsrk').read_text()==base[base.index('fn base_unit'):base.index('fn base_escape')]+base[base.rindex('@export_abi'):]
    assert P('support/key_quote.lsrk').read_bytes()==P('../snapshot/support/key_quote.lsrk').read_bytes()
    stage['base']=latest.name
    # Recorded sweeps hold only on the compiler, file, joined K, tests and
    # vectors they ran on; a stale row fails here and is swept again.
    import sweeps
    stage['mutation_sweeps']=sweeps.check()
    src=work/'inspect.lsrk'
    body=sources()
    src.write_text(body)
    stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    abi=work/'abi'
    abi.mkdir(exist_ok=True)
    for arch in ['native64','wasm32']:
        flags=['--lean','--target='+arch]
        result=json.loads(run(laser,'verify',src,*flags,'--json'))
        assert result['ok'] and result['lean_certify_ok']
        approved=result['lean_approved_sites']
        stage[arch]=dict(approved=approved,residual=result['lean_total_sites']-approved)
        args=['-o',work/'inspect.wasm'] if arch=='wasm32' else ['--emit-abi',abi,'--static-lib',abi/'libinspect.a']
        run(laser,'build',src,*flags,'--release',*args)
    stage=evidence['rungs'][2]={}
    if mode!='k': harvest()
    if mode=='bench': return
    probe=work/'replay.lsrk'
    probe.write_text(body+replay.tests()+replay.captured())
    report=json.loads(run(laser,'test',probe,'--json'))
    assert report['ok'] and len(report['entries'])==1 and report['entries'][0]['status']=='complete'
    n=report['passed']
    assert n==len(report['entries'][0]['tests']) and n
    stage.update(passed=n,arms=['native -O3','ASan/UBSan forced checks','Pilot'])
    wasm=work/'replay.wasm'
    run(laser,'build',probe,'--lean','--release','--target=wasm32','-o',wasm)
    stage['wasm']=int(run('node','../oracle/wasm_test.js',wasm))
    assert n==stage['wasm']
    stage['refused']=[]
    # These helpers are now internal to a typed K transaction. Challenge
    # their contributions as well as bypassing the outer ABI in Rust.
    internal=[
        ('ledger','if turns[i]==index: return as_i64(i)','if turns[i]!=index: return as_i64(i)'),
        ('loans','ce_walk(opened:engine.session!=0','ce_walk(opened:false'),
        ('loans','return suffix.first+1','return suffix.first'),
        ('styles','if token.view!=view: continue','if token.view==view: continue'),
        ('ledger','turns.take_mut(live+1),index:', 'turns.take_mut(live+1),index:0'),
        ('ledger','ce_inspect_mask(native:,secure:,refusal:', 'ce_inspect_mask(native:,secure:false,refusal:'),
        ('ledger','key:input.tail(key.first).take(key.count)', 'key:b""'),
        ('catalog','if index<as_i64(store.count):','if index>as_i64(store.count):'),
        ('walk','ce_scene(readable:row.readable!=0','ce_scene(readable:false'),
        ('walk','if not ce_inspect_push(children:', 'if ce_inspect_push(children:'),
        ('subjects','active:ce_inspect_active(edit regions:,key:)', 'active:false'),
        ('subjects','ce_inspect_read(op:as_u8(args[0])','ce_inspect_read(op:0'),
        ('subjects','ce_inspect_paths(text:,ends:,edit rows:order)','ce_inspect_paths(text:b"",ends:,edit rows:order)'),
    ]
    for old,new in [
        ('tail[mid]=58','tail[mid]=59'),('cols>=2','cols>2'),
        ('seeds&60','seeds&28'),('events=513','events=2'),
        ('line=st[5]','line=st[6]'),('if tag==115:', 'if tag==117:'),
        ('if turns[mid]<index:', 'if turns[mid]<=index:'),
        ('if kind==2: return 4','if kind==2: return 5'),
        ('if test and not native:', 'if test and native:'),
        ('if completed==3 and not opened:', 'if completed==3 and opened:'),
        ('if verification: mode=3','if verification: mode=1'),
        ('if duplicate: continue','if duplicate: break'),
        ('if tag>=kinds.len:', 'if tag<kinds.len:')]+[(a,b) for _,a,b in internal]:
        assert body.count(old)==1,old
        test=replay.tests()
        suite='lifecycle'
        if old.startswith('if completed'): suite='design'
        if old.startswith('tail'): suite='place'
        if old in ('cols>=2','seeds&60','events=513'): suite='image'
        if old.startswith('line'): suite='decl'
        if old.startswith('if tag=='): suite='keys'
        if old.startswith('if tag>='): suite='event'
        if old.startswith('if duplicate'): suite='select'
        if old.startswith('if verification'): suite='compile'
        if old.startswith('if turns'): suite='history'
        if old.startswith('if kind'): suite='arms'
        for group,needle,_ in internal:
            if old==needle: suite=group
        selected=[c for c in re.split(r'(?=@export_abi\npub fn test_ce_)',test) if 'fn test_ce_inspect_'+suite in c]
        assert selected
        mutant=work/'mutant.lsrk'
        modules={'loans':['runtime','loans'],'styles':['selection','styles'],
                 'ledger':['runtime','ledger'],'catalog':['publication','catalog'],
                 'walk':['runtime','walk'],'subjects':['runtime','selection','styles','subjects'],
                 'design':['publication'], 'compile':['publication','compile'],
                 'select':['selection'], 'event':['selection'], 'image':['canonical'],
                 'place':['vendor/base/007/radix','place']}
        files=['vendor/base/007/text']+modules.get(suite,['runtime'])
        subset=sources([name+'.lsrk' for name in files])
        if suite in ['keys','decl']:
            subset=sources([p for p in P('join.list').read_text().splitlines() if 'observe' not in p and 'digest' not in p and 'location' not in p])
        elif 'runtime' in files: subset+=P('development.lsrk').read_text().split('@export_abi')[0]
        assert subset.count(old)==1
        mutant.write_text(subset.replace(old,new)+'\n'.join(selected))
        run(laser,'test',mutant,fail=True)
        stage['refused'].append([old,new])
    print(n,'passed per arm')
    if mode!='k':
        integration.harvest(rust,work,run,stage,mode=='record')
    evidence['verified_rung']=2
    if mode=='k': return
    stage=evidence['rungs'][3]={}
    integration.integrated(rust,work,stage)
    # The gate: every suite passes, or fails exactly as the stock crate does,
    # test by test and error by error (WORKAROUNDS, "31 reviews", item 7).
    # Rung 3 itself needs every suite clean; a stock failure keeps rung 2.
    evidence['passed']=stage['passed']
    evidence['rung3_clean']=stage['clean']
    if stage['clean']: evidence['verified_rung']=3
    if not stage['passed']: sys.exit(1)

try:
    main()
except Exception as error:
    stage['error']=str(error)
    raise
finally:
    # Evidence goes to the build directory unless CE_EVIDENCE names a file,
    # so a check never edits the tracked tree by default.
    if mode in ('check','record'):
        out=P(os.environ.get('CE_EVIDENCE') or work/'evidence.json')
        out.write_text(json.dumps(evidence,indent=2)+'\n')
        print('evidence',out)
