"""oracle_turns: support.lsrk, sensitive.lsrk, kept.lsrk and
fixture_text.lsrk under Lean on native64 and wasm32, their tests on every
native arm and on Wasm, differentials against the unmodified Rust they
port (script_bytes.rs and collections.rs on generated cases; routes.rs
`sensitive`, `visit_frame` and `kept_controls` on compiled plans;
turn-correctness.rs's fixture text on fixtures and generated text), and
seeded faults that the tests or the differential must refuse. sensitive.lsrk and kept.lsrk import
shared/plan_view.lsrk, staged beside them."""
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
rust = Path(env.get('RUST_TREE') or env['EXACT3_BASE'])
here = Path.cwd()
evidence = dict(compiler_pin=env.get('K_PIN') or env['LASER_PIN'], rust_pin=env.get('EXACT3_PIN'),
                host=platform.platform(), failures=[], commands=[])
# (label, good, bad): the good text occurs exactly once in its file.
SUPPORT_FAULTS = [
    ('script open', 'let piece=at+7', 'let piece=at+8'),
    ('empty body', 'if stop>close+1:', 'if stop>=close+1:'),
    ('body start', 'dst[n*2]=close+1', 'dst[n*2]=close'),
    ('close before next', 'let stop=web_turns_find(s: html.take(end), from: close+1, want: b"</script>")',
     'let stop=web_turns_find(s: html, from: close+1, want: b"</script>")'),
    ('missing gt', 'if close==WEB_TURNS_NONE: return -2', 'if close==WEB_TURNS_NONE: return as_i64(n)'),
    ('excess count', 'if sizes.len>ceilings.len:', 'if sizes.len>=ceilings.len:'),
    ('size compare', 'if sizes[i]>ceilings[i]:', 'if sizes[i]>=ceilings[i]:'),
    ('script ordinal', 'x: as_u64(i)+1', 'x: as_u64(i)'),
    ('decimal digit', 'digits[19-i]=as_u8(48+v%10)', 'digits[19-i]=as_u8(49+v%10)'),
    ('length byte', 'dst[start+1]=as_u8((len/256)%256)', 'dst[start+1]=as_u8(len%256)'),
    ('dot component', 'if j-i==1 and p[i]==46:', 'if j-i==1 and p[i]==47:'),
    ('leading dot', '\tif ca!=cb: return false\n', '\n'),
    ('root', '\tif ra!=rb: return false\n', '\n'),
    ('component length', '\t\tif la!=sb[1]-sb[0]: return false\n', '\n'),
    ('port id', 'if id.len!=want.len or not id.eq_at(0, want): return false',
     'if not web_turns_at(s: id, at: 0, want:): return false'),
    ('second source', 'b"apps/notebook-auth/app.contract"', 'b"apps/notebook-auth/app.contracts"'),
]
SENSITIVE_FAULTS = [
    ('text input type', 'const WEB_TURNS_TEXT_INPUT: u32=5', 'const WEB_TURNS_TEXT_INPUT: u32=4'),
    ('control type', 'const WEB_TURNS_CONTROL: u32=8', 'const WEB_TURNS_CONTROL: u32=9'),
    ('type property', 'const WEB_TURNS_PROP_TYPE: u32=15', 'const WEB_TURNS_PROP_TYPE: u32=16'),
    ('autocomplete property', 'const WEB_TURNS_PROP_AUTOCOMPLETE: u32=252', 'const WEB_TURNS_PROP_AUTOCOMPLETE: u32=251'),
    ('vertical tab', 'return c==32 or c==9 or c==10 or c==12 or c==13', 'return c==32 or c==9 or c==10 or c==11 or c==12 or c==13'),
    ('form feed', 'or c==12 or c==13', 'or c==13'),
    ('case fold', 'if c>=65 and c<=90: c+=32', 'if c>=65 and c<=90: c+=31'),
    ('lower bound', 'if c>=65 and c<=90:', 'if c>=66 and c<=90:'),
    ('cc prefix', 'if t.len>=3 and web_turns_caseless(s: t.take(3), want: b"cc-"): return true',
     'if t.len>=3 and web_turns_caseless(s: t.take(3), want: b"cc_"): return true'),
    ('off token', 'want: b"off"): return true', 'want: b"of"): return true'),
    ('last token', 'return value.len>start and web_turns_autofill_token(t: value.tail(start))',
     'return false'),
    ('token start', 'start=i+1', 'start=i'),
    ('non-literal', 'if s==web_view_none(): return 1', 'if s==web_view_none(): return 0'),
    ('string table', 'if s>=strs.len/2: return -2', 'if s>=strs.len/2: return 0'),
    ('password word', 'hit=web_turns_caseless(s: value, want: b"password")', 'hit=web_turns_caseless(s: value, want: b"passwd")'),
    ('type first', 'if typed!=0: return typed', 'if typed==-2: return typed'),
    ('control autocomplete', 'if input or kind==WEB_TURNS_CONTROL:', 'if input:'),
    ('any first', '		if s!=0: return s', '		if s==1: return s'),
]
KEPT_FAULTS = [
    ('each kind', 'const WEB_TURNS_EACH: u32=2', 'const WEB_TURNS_EACH: u32=1'),
    ('input event', 'const WEB_TURNS_INPUT_EVENT: u32=37', 'const WEB_TURNS_INPUT_EVENT: u32=36'),
    ('value property', 'const WEB_TURNS_PROP_VALUE: u32=17', 'const WEB_TURNS_PROP_VALUE: u32=15'),
    ('stack verb', 'const WEB_TURNS_STACK: u8=15', 'const WEB_TURNS_STACK: u8=14'),
    ('visit key', 'want: b"\\x0a\\x00\\x00\\x0c\\x00\\x00\\x28")', 'want: b"\\x0a\\x00\\x00\\x0c\\x01\\x00\\x28")'),
    ('router byte', 'want[2]=as_u8((router/256)%256)', 'want[2]=as_u8(router%256)'),
    ('field operand', '		want[7]=0\n', '		want[7]=1\n'),
    ('no router', '	if router==WEB_TURNS_ABSENT: return -1\n', '\n'),
    ('first each', '				if eaches==0:\n					stack=id', '				if eaches<=1:\n					stack=id'),
    ('second each', '				if eaches==1: second=id', '				if eaches==0: second=id'),
    ('frame count', '			frames+=1\n', '\n'),
    ('only each', '		if eaches==1: return as_i64(stack)', '		if eaches>=1: return as_i64(stack)'),
    ('tab depth', 'let tab_at=depth+1+', 'let tab_at=depth+'),
    ('second frame', 'if eaches!=2 or second!=tab or', 'if eaches!=2 or'),
    ('tab key', 'or not web_turns_keyed(regions:, code:, r: tab): return -1', ': return -1'),
    ('tab subject', 'if not web_turns_router_subject(regions:, code:, r: tab, router:, op: 12, arg: 1): return -1',
     'if not web_turns_router_subject(regions:, code:, r: tab, router:, op: 12, arg: 2): return -1'),
    ('cycle', '	if arm!=WEB_TURNS_ABSENT: return -2\n', '\n'),
    ('owned guard', 'if owners[s]!=WEB_TURNS_ABSENT: owned=true', 'if owners[s]==WEB_TURNS_ABSENT: owned=true'),
    ('sensitive guard', '	if guard==1: return 0\n', '\n'),
    ('guard panic', '	if guard==-2: return -2\n', '\n'),
    ('text input', 'if nodes[i*8]==5 and', 'if nodes[i*8]!=8 and'),
    ('value slot', 'let slot=web_turns_word(code:, at: off+1)', 'let slot=web_turns_word(code:, at: off)'),
    ('value return', 'code[off]==6 and code[off+5]==40', 'code[off]==6'),
    ('frame panic', '					if f==-2: return -2\n', '\n'),
    ('triple region', 'dst[n*3+2]=as_u32(f)', 'dst[n*3+2]=slot'),
]
TEXT_FAULTS = [
    ('arm padding', 'x: as_u64(arm), width: 2)', 'x: as_u64(arm), width: 1)'),
    ('child arms', 'if arms>1: children=arms-1', 'if arms>2: children=arms-1'),
    ('root gate', 'if distinct and arm!=0:', 'if distinct:'),
    ('root last', 'if k<children: arm=k+1', 'if k<=children: arm=k+1'),
    ('toggle text', 'b" = !enabled")', 'b" = !enable")'),
    ('empty pattern', 'if source.len!=0: return -2', 'if source.len>1: return -2'),
    ('one match', 'if web_turns_text_count(s: source, want: from)!=1: return -2', 'if web_turns_text_count(s: source, want: from)>1: return -2'),
    ('non-overlapping', 'at=i+want.len', 'at=i+1'),
    ('carriage return', 'if nl>at and s[nl-1]==13: end=nl-1', 'if nl>at and s[nl-1]==10: end=nl-1'),
    ('split past end', 'if end>as_u64(views.len): return -2', 'if end>=as_u64(views.len): return -2'),
    ('char boundary', '	if cut<views.len and web_turns_text_inside(c: views[cut]): return -2\n', '\n'),
    ('two dropped', 'text: visits.tail(v+2).take(len-2))', 'text: visits.tail(v+1).take(len-1))'),
    ('line join', 'if not first: w=web_turns_text_put(edit dst:, at: w, text: b"\\n")', 'if first: w=web_turns_text_put(edit dst:, at: w, text: b"\\n")'),
    ('loop header', 'b"      for visit in stack(nav) key=visit.id:\\n")', 'b"      for visit in stack(nav) key=visit.id:")'),
    ('gate state', 'b" = true\\n  state count = 0")', 'b" = true\\n  state count = 1")'),
    ('gate follower', 'if after<reader.len and (reader[after]==44 or reader[after]==93): return true',
     'if after<reader.len and reader[after]==44: return true'),
    ('root gate slot', 'if not web_turns_text_gate(reader:, arm: 0, gate: 1): return false', 'if not web_turns_text_gate(reader:, arm: 0, gate: 0): return false'),
    ('child gate slot', 'if not web_turns_text_gate(reader:, arm: k, gate: k+1): return false', 'if not web_turns_text_gate(reader:, arm: k, gate: k): return false'),
    ('zero slot', 'if ok and v!=0: n+=1', 'if ok: n+=1'),
    ('slot letter', 'reader[start]==115', 'reader[start]==83'),
    ('slot overflow', '						if ok and v>(18446744073709551615-d)/10: ok=false\n', '\n'),
    ('word upper', 'word=(c>=48 and c<=57) or (c>=65 and c<=90) or (c>=97 and c<=122)', 'word=(c>=48 and c<=57) or (c>=97 and c<=122)'),
]
FAULTS = {'support': SUPPORT_FAULTS, 'sensitive': SENSITIVE_FAULTS, 'kept': KEPT_FAULTS, 'fixture_text': TEXT_FAULTS}
FILES = ('support', 'sensitive', 'kept', 'fixture_text')
shared = (here/'..'/'shared').resolve()


def clean(text):
    for k in ('LASER', 'TMPDIR', 'CARGO_TARGET_DIR', 'LASER_CACHE_DIR', 'EXACT3_BASE'):
        if k in env:
            text = text.replace(env[k], '$'+k).replace(str(Path(env[k]).resolve()), '$'+k)
    return text.replace(str(here), '$GROUP')


def run(*cmd, cwd=None, extra=None):
    label = clean(shlex.join(map(str, cmd)))
    evidence['commands'].append(label)
    print(label[:140], flush=True)
    p = subprocess.run(list(map(str, cmd)), capture_output=True, text=True, cwd=cwd,
                       env={**env, **(extra or {})})
    if p.returncode:
        raise RuntimeError(clean(label+'\n'+p.stdout[-3000:]+p.stderr[-3000:]))
    return p.stdout


def stage(folder, edits=None):
    """The group's K files and shared/plan_view.lsrk in folder, with
    edits {file: text} applied."""
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir(parents=True)
    for other in here.glob('*.lsrk'):
        shutil.copyfile(other, folder/other.name)
    shutil.copyfile(shared/'plan_view.lsrk', folder/'plan_view.lsrk')
    for name, text in (edits or {}).items():
        (folder/name).write_text(text)
    return folder


def test(folder, name):
    cmd = [laser, 'test', str(folder/(name+'_tests.lsrk')), '--json', '--native-timeout-ms', '3600000']
    p = subprocess.run(cmd, capture_output=True, text=True)
    evidence['commands'].append(clean(shlex.join(cmd)))
    result = json.loads(p.stdout)
    entries = result.get('entries', [])
    if (result.get('test_report_version') != 2 or len(entries) != 1
            or entries[0]['status'] != 'complete' or result.get('entry_errors')):
        raise RuntimeError(clean(f'incomplete laser test run (exit {p.returncode}): '
                                 + json.dumps({k: result.get(k) for k in ('entry_errors', 'entries')})[:3000]))
    result['exit'] = p.returncode
    return result


def harness():
    """The cargo package of oracle/differential.rs, linked to the K
    library in work/abi."""
    pkg = work/'differential'
    (pkg/'src').mkdir(parents=True, exist_ok=True)
    (pkg/'Cargo.toml').write_text(f'''[package]
name = "turns-differential"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
brotlic = "0.8.4"
exact-diag = {{ path = "{rust/'diag'}" }}

[workspace]
''')
    lock = rust/'Cargo.lock'
    if not (pkg/'Cargo.lock').exists():
        shutil.copyfile(lock, pkg/'Cargo.lock')
    (pkg/'build.rs').write_text(f'''fn main() {{
    println!("cargo:rustc-link-search=native={work/'abi'}");
    println!("cargo:rustc-link-lib=static=support");
    println!("cargo:rerun-if-changed={work/'abi'/'libsupport.a'}");
}}
''')
    main = (here/'oracle'/'differential.rs').read_text()
    (pkg/'src'/'main.rs').write_text(main.replace('@RUST@', str(rust)).replace('@ABI@', str(work/'abi')))
    return pkg


def routes_cut():
    """routes.rs from `type KeptRow` to the end of `kept_controls`, cut
    verbatim."""
    text = (rust/'web'/'tests'/'support'/'routes.rs').read_text()
    start = text.index('\ntype KeptRow')
    end = text.index('\n#[test]\nfn tabs_own_editors_follow_plan_eligibility')
    return text[start+1:end]


def plans_harness():
    """The cargo package of oracle/plans.rs, linked to the K library built
    from kept.lsrk (with sensitive.lsrk and plan_view.lsrk) in
    work/abi-routes."""
    pkg = work/'sensitive-differential'
    abi = work/'abi-routes'
    (pkg/'src').mkdir(parents=True, exist_ok=True)
    (pkg/'Cargo.toml').write_text(f'''[package]
name = "turns-sensitive"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
contract = {{ path = "{rust/'contract'/'cli'}" }}
exact-kernel-style = {{ path = "{rust/'kernel'/'style'}" }}
exact-plan = {{ path = "{rust/'plan'}" }}

[workspace]
''')
    if not (pkg/'Cargo.lock').exists():
        shutil.copyfile(rust/'Cargo.lock', pkg/'Cargo.lock')
    (pkg/'build.rs').write_text(f'''fn main() {{
    println!("cargo:rustc-link-search=native={abi}");
    println!("cargo:rustc-link-lib=static=kept");
    println!("cargo:rerun-if-changed={abi/'libkept.a'}");
}}
''')
    main = (here/'oracle'/'plans.rs').read_text()
    main = main.replace('@RUST@', str(rust)).replace('@ABI@', str(abi)).replace('@SHARED@', str(shared))
    (pkg/'src'/'main.rs').write_text(main.replace('@ROUTES@', routes_cut()))
    return pkg


def text_cut():
    """turn-correctness.rs from `fn distinct_narrow_gates` to its end,
    verbatim but for the covered-gates `include_str!` path."""
    text = (rust/'web'/'tests'/'turn-correctness.rs').read_text()
    cut = text[text.index('\nfn distinct_narrow_gates(')+1:]
    old = 'include_str!("fixtures/covered-gates.contract")'
    assert cut.count(old) == 1
    return cut.replace(old, 'include_str!("'+str(rust/'web'/'tests'/'fixtures'/'covered-gates.contract')+'")')


def text_harness():
    """The cargo package of oracle/text.rs (no dependencies), linked to
    the K library built from fixture_text.lsrk in work/abi-text."""
    pkg = work/'text-differential'
    abi = work/'abi-text'
    (pkg/'src').mkdir(parents=True, exist_ok=True)
    (pkg/'Cargo.toml').write_text('''[package]
name = "turns-text"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]
''')
    (pkg/'build.rs').write_text(f'''fn main() {{
    println!("cargo:rustc-link-search=native={abi}");
    println!("cargo:rustc-link-lib=static=fixture_text");
    println!("cargo:rerun-if-changed={abi/'libfixture_text.a'}");
}}
''')
    main = (here/'oracle'/'text.rs').read_text()
    main = main.replace('@RUST@', str(rust)).replace('@ABI@', str(abi))
    (pkg/'src'/'main.rs').write_text(main.replace('@CUT@', text_cut()))
    return pkg


def differential(folder, name):
    """support.lsrk's harness; for sensitive and kept the plans harness
    over the library built from kept.lsrk; for fixture_text the text
    harness."""
    top, lib, harness_of, target = {
        'support': ('support', 'abi', harness, 'differential-target'),
        'sensitive': ('kept', 'abi-routes', plans_harness, 'sensitive-target'),
        'kept': ('kept', 'abi-routes', plans_harness, 'sensitive-target'),
        'fixture_text': ('fixture_text', 'abi-text', text_harness, 'text-target'),
    }[name]
    abi = work/lib
    if abi.exists():
        shutil.rmtree(abi)
    abi.mkdir()
    run(laser, 'build', folder/(top+'.lsrk'), '--release', '--lean', '--static-lib', abi/('lib'+top+'.a'), '--emit-abi', abi)
    pkg = harness_of()
    cmd = ['cargo', 'run', '--release', '--offline', '--quiet', '--manifest-path', str(pkg/'Cargo.toml')]
    evidence['commands'].append(clean(shlex.join(cmd)))
    p = subprocess.run(cmd, capture_output=True, text=True,
                       env={**env, 'CARGO_TARGET_DIR': str(work/target),
                            'TURNS_SCRATCH': str(work/'docs')})
    return p


def main():
    staged = stage(work/'stage')
    for name in FILES:
        file = name+'.lsrk'
        row = evidence[file] = {}
        for target in ('native64', 'wasm32'):
            data = json.loads(run(laser, 'verify', staged/file, '--lean', '--target='+target, '--json'))
            assert data['ok'] and data['lean_certify_ok'] and data['verification_mode'] == 'lean4', data
            row[target] = dict(approved=data['lean_approved_sites'],
                               residual=data['lean_total_sites']-data['lean_approved_sites'])
        result = test(staged, name)
        declared = (here/(name+'_tests.lsrk')).read_text().count('pub fn test_')
        assert result['ok'] and result['exit'] == 0 and result['passed'] == declared and result['failed'] == 0, result
        assert result['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot'], result['arms']
        row.update(tests=result['passed'], arms=result['arms'])
        wasm = work/(name+'_tests.wasm')
        run(laser, 'build', staged/(name+'_tests.lsrk'), '--release', '--lean', '--target=wasm32', '-o', wasm)
        row['wasm_tests'] = int(run('node', here/'..'/'shared'/'oracle'/'wasm.mjs', wasm, str(declared)))
        assert row['wasm_tests'] == declared
        p = differential(staged, name)
        if p.returncode:
            raise RuntimeError(clean(f'{name} differential failed on the unchanged K\n'+p.stdout[-2000:]+p.stderr[-3000:]))
        row['differential'] = json.loads(p.stdout.strip().splitlines()[-1])
        print(name, 'differential', row['differential'], flush=True)
        source = (here/file).read_text()
        row['refused'] = {}
        for label, good, bad in FAULTS[name]:
            assert source.count(good) == 1, (label, good)
            seeded = stage(work/'seeded', {file: source.replace(good, bad)})
            refused = test(seeded, name)
            if not refused['ok'] and refused['exit'] == 1 and refused['failed'] > 0:
                row['refused'][label] = 'tests'
                continue
            d = differential(seeded, name)
            assert d.returncode == 1 and 'MISMATCH' in d.stderr, (label, 'survived', d.returncode, d.stderr[-500:])
            row['refused'][label] = 'differential'
        # Leave the unchanged library in its abi folder for later runs.
        differential(staged, name)
        print(file, row['tests'], 'tests,', row['wasm_tests'], 'on wasm,', len(row['refused']), 'faults refused', flush=True)


try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
