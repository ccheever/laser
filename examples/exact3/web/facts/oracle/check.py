"""Rebuild the plan readers, then compare the publication decisions."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
from replay import module, replay
from rust import compile_oracle

env = os.environ
# Vector ops that exercise each owner's seeded faults (label prefix).
SCOPES = [('hint ', {'hints'}), ('nav ', {'navigation'}),
          ('address ', {'carries', 'properties', 'urls', 'findings'}),
          ('payload ', {'payloads', 'credential'})]
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1:] or ['check']
evidence = dict(compiler_pin=env.get('K_PIN') or env['LASER_PIN'], rust_pin=env['EXACT3_PIN'],
                host=platform.platform(), failures=[])
stage = evidence['rung1'] = {'commands': []}


def clean(text):
    for k in ('LASER', 'TMPDIR', 'CARGO_TARGET_DIR', 'RUST_TREE', 'LASER_CACHE_DIR'):
        if k in env:
            text = text.replace(env[k], '$'+k).replace(str(Path(env[k]).resolve()), '$'+k)
    return text.replace(str(Path.cwd()), '$FACTS')


def run(*cmd, reject=False, **kwargs):
    label = clean(shlex.join(list(map(str,cmd))))
    stage['commands'].append(label)
    print(label[:128], flush=True)
    p = subprocess.run(cmd, capture_output=True, text=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-1400:]+p.stderr[-2600:])
    return p.stdout


def build():
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        rel = path.relative_to('vendor')
        upstream = Path('../../')/rel
        if rel.parts[0] == 'base':
            base = Path('../../base/snapshot')
            version = max(p.name for p in base.iterdir() if p.name.isdigit())
            upstream = base/version/path.name
        if path.read_bytes() != upstream.read_bytes():
            raise ValueError(f'{path} differs from {upstream}')
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    for name in ('ascii','digest','fields','number','radix'):
        shutil.copyfile('vendor/base/006/'+name+'.lsrk',work/(name+'.lsrk'))
    src = work/'webfacts.lsrk'
    src.write_text(module(Path('.')))
    stage['sha256'] = hashlib.sha256(src.read_bytes()).hexdigest()
    for target in ['native64','wasm32']:
        result = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
        args = (['--static-lib',work/'libwebfacts.a','--emit-abi',work] if target=='native64'
                else ['--target=wasm32','-o',work/'webfacts.wasm'])
        output = run(laser,'build',src,'--release','--lean',*args)
        a,t = map(int,re.search(r'(?:LEAN |^  )(\d+)/(\d+)(?: CheckIr sites approved by Lean|\)|,)',output,re.M).groups())
        stage[target] = dict(approved=a,residual=t-a)
    return src.read_text()


def compare():
    root = Path(env['RUST_TREE'])
    version = run('rustc','--version').strip()
    assert version.split()[1] == re.search(r'channel = "(.*?)"', (root/'rust-toolchain.toml').read_text())[1]
    evidence['rustc'] = version
    original = compile_oracle(work,run)
    result = run(original)
    if result != Path('oracle/vectors.jsonl').read_text():
        raise ValueError('Rust oracle differs from the committed vectors')
    passed,short = map(int,run(original,'1100000').split())
    assert passed>=1000000 and short>0 and passed+short==1100000
    stage['list_writer'] = dict(seed='9caad5d7134213',compared=passed,short=short)
    stage['vectors'] = result.count('\n')
    stage['sha256'] = hashlib.sha256(result.encode()).hexdigest()
    shutil.copyfile(root/'web/src/baked_arms.rs',work/'reference.rs')
    shutil.copyfile('oracle/compare.rs',work/'compare.rs')
    run('rustc','--edition=2021','-Cpanic=abort','-O',work/'compare.rs','@'+str(work/'deps.args'),
        '-L',work,'-lstatic=webfacts','-o',work/'compare',env=dict(env,BINDINGS=str(work/'webfacts.rs')))
    if mode == ['bench']:
        sys.path.append(str(Path('../oracle').resolve()))
        from bench import benchmark
        benchmark(work/'compare',evidence,'96 mixed guard subjects over one reserved-derive table')
        return
    yes,no = map(int,run(work/'compare','2100000').split())
    assert yes+no==2100000 and min(yes,no)>=1000000
    stage['generated'] = dict(seed='7acc98b144ca29d1',marked=yes,unmarked=no,branch_variants=yes)
    stage['skip_refused'] = []
    for name in ['mark','guard','branch']:
        run(work/'compare','100',name,reject=True,cwd=work)
        stage['skip_refused'].append(name)


def complete(result):
    """Update 7: the one named file ran to the end (no entry error and no
    native timeout). Otherwise it is neither a pass nor a refusal."""
    entries = result.get('entries', [])
    assert result.get('test_report_version')==2 and not result.get('entry_errors'), result
    assert len(entries)==1 and entries[0]['status']=='complete', entries
    return result


def tests(src):
    cases = replay(Path('.'))
    path = work/'testfacts.lsrk'
    path.write_text(src+cases)
    result = complete(json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000')))
    assert result['ok'] and result['passed']==cases.count('pub fn test_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'], arms=result['arms'])
    wasm = work/'replay.wasm'
    run(laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm)
    calls = int(run('node','oracle/wasm.mjs',wasm,str(result['passed'])))
    assert calls == result['passed']
    stage['wasm_calls'] = calls
    faults = [
        ('arm polarity','if value==0: return 1','if value==0: return 0'),
        ('guard spelling','#app-data-guard-true','#app-data-guard-truE'),
        ('alias chase','first.op==7 and second.op==40','first.op==8 and second.op==40'),
        ('selected only','selected[id]==0','selected[id]==1'),
        ('Boolean check','plan_value_tag(value)!=1','plan_value_tag(value)!=0'),
        ('return suffix','last.op!=40','last.op!=39'),
        ('reuse','if guards[test]==0:', 'if guards[test]>=0:'),
        ('room','if dst.len-used<3:', 'if dst.len-used<=3:'),
        ('guard body','dst[n+3]=7','dst[n+3]=8'),
        ('timer order','row=ids[index]','row=index'),
        ('style demand','return choice or length','return choice and length'),
        ('live path','if ordinal==PLAN_NONE: return true','if ordinal==PLAN_NONE: return false'),
        ('route map','if id==region: return','if id!=region: return'),
        ('map hash','v: as_u64(size)','v: as_u64(id)'),
        ('component exclusion','kind!=1 or component[i]==0','kind!=1 or component[i]!=0'),
        ('child identity','rows[used+3]=i','rows[used+3]=kind'),
        ('runtime carrier','carrier==1 and not extended','carrier==2 and not extended'),
        ('nested check','forEach(item=>','forEach(it=>'),
        ('path separator','path.push(46)','path.push(44)'),
        ('visit exclusion','excluded[j]==i','excluded[j]!=i'),
        ('script escape','b: escaped.as_slice().take(as_u32(n))','b: quoted.as_slice().take(stop)'),
        ('optional write','(v=>v==null?v:', '(v=>v!=null?v:'),
        ('finite helper','dst[i]=finite[i]','dst[i]=0'),
        ('hint threshold','const WEB_HINT_LONG: u32=200','const WEB_HINT_LONG: u32=201'),
        ('hint list kind','kind==WEB_HINT_SCROLL_VIEW or kind==WEB_HINT_LIST','kind==WEB_HINT_SCROLL_VIEW'),
        ('hint clip','b: b"clip")','b: b"clap")'),
        ('hint projection','if (got>>32)!=0:','if (got>>32)==0:'),
        ('hint key order','let c=web_hint_order(keys:, a: table.at(mid), b: e)','let c=web_hint_order(keys:, a: e, b: table.at(mid))'),
        ('hint route arm','if index!=chosen: return false','if index==chosen: return false'),
        ('hint written','if bindings[at+2]==0: continue','if bindings[at+2]==1: continue'),
        ('nav router','if router==PLAN_NONE: return 0','if router==PLAN_NONE: return 1'),
        ('nav anchor','handlers[at+3]==1 and anchor:','handlers[at+3]==1:'),
        ('nav href','if a.len!=hl or not a.eq_at(0, code.tail(ho).take(hl)): return 0','if a.len!=hl: return 0'),
        ('nav navigate','const WEB_NAV_NAVIGATE: u32=13','const WEB_NAV_NAVIGATE: u32=12'),
        ('nav body','want[8]=33','want[8]=34'),
        ('address carries','if function==34 or function==35 or function==40: return 0','if function==34 or function==35: return 0'),
        ('address property','if index==2: return 42','if index==2: return 43'),
        ('address last name','if s.len==name.len and s.eq_at(0, name): found=i','if s.len==name.len and s.eq_at(0, name) and found==PLAN_NONE: found=i'),
        ('address secret','if inner.len<7 or not inner.eq_at(0, b"secret:"):','if true:'),
        ('address replace','(best==PLAN_NONE or source<=best)','(best==PLAN_NONE or source<best)'),
        ('address unique','if leaks[at+1]==2:','if leaks[at+1]==9:'),
        ('address digits','buf[9-n]=as_u8(48+v%10)','buf[9-n]=as_u8(49+v%10)'),
        ('address message','s: b" reaches ")','s: b" reach ")'),
        ('payload container arm','a=regions[r*WEB_VIEW_REGION+2]','a=WEB_VIEW_NONE'),
        ('payload param offset','	let p=args+offset\n','	let p=args+offset+1\n'),
        ('payload keyboard detail','let d=web_view_parameter(handlers:, actions:, h:, offset: 1)','let d=web_view_parameter(handlers:, actions:, h:, offset: 0)'),
        ('payload on control','if checkbox: carried=WP_CHECKED','if false: carried=WP_CHECKED'),
        ('payload select type','want: b"select")','want: b"selekt")'),
        ('payload scroll window','if p!=PLAN_NONE and windowed[site]==1:','if p!=PLAN_NONE:'),
        ('payload credential carried','if carried==WP_TEXT or carried==WP_CONTROL or carried==WP_KEYED:','if carried==WP_TEXT:'),
        ('payload option owner','if select[o]==target:','if select[o]==o:'),
        ('payload shown text','else if carried==WP_TEXT or carried==WP_CONTROL:','else if carried==WP_TEXT:'),
        ('payload range props','else if carried==WP_NUMBER or range:','else if carried==WP_NUMBER:'),
        ('payload seed receivers','if e==WP_INPUT or e==WP_CHANGE or wp_keyboard(e):','if e==WP_INPUT or wp_keyboard(e):'),
        ('payload href owner param','						at=wp_emit(edit dst:, at:, tag: 0, site: target, ref: href, action: handlers[owner*4+1], param: p)','						at=wp_emit(edit dst:, at:, tag: 0, site: target, ref: href, action: handlers[owner*4+1], param: p+1)')]
    path = work/'seeded.lsrk'
    stage['refused'] = []
    for label, good, bad in faults:
        assert src.count(good)==1, good
        # A fault in an owner is seeded against that owner's vector rows
        # only; those rows alone must refuse it. The full suite already ran
        # unmutated above.
        ops = next((o for prefix, o in SCOPES if label.startswith(prefix)), None)
        stage.setdefault('scopes', {})[label] = sorted(ops) if ops else 'all'
        path.write_text(src.replace(good,bad)+(replay(Path('.'), ops) if ops else cases))
        refused = complete(json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000', reject=True)))
        assert not refused['ok'] and refused['failed']>0
        stage['refused'].append(label)


def main():
    global stage
    if mode not in (['check'],['k'],['bench']):
        raise SystemExit('usage: ./check.sh [k|bench]')
    src = build()
    stage = evidence['rung2'] = {'commands': []}
    if mode != ['k']:
        compare()
        if mode == ['bench']: return
    tests(src)
    print('passed',stage['passed'],'wasm',stage['wasm_calls'],'faults',len(stage['refused']))


try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    if mode == ['check']:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
