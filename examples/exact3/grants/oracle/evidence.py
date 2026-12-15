"""Only publish evidence after every stage of check.sh succeeds."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import json, os, platform, re, subprocess

from adapter import ownership
from base import check as check_base
base_files = check_base()
required = ownership.verify()

root = Path(os.environ['RUST_TREE'])
scratch = Path(os.environ['GR_WORK'])
pin = os.environ['GR_PIN']

def log(name):
    return (scratch / (name + '.log')).read_text()

def numbers(name, pattern):
    return tuple(map(int, re.search(pattern, log(name)).groups()))

def rust_counts(name):
    return [int(x) for x in re.findall(r'test result: ok\. (\d+) passed; 0 failed', log(name)) if int(x)]

def sha(path):
    return sha256(Path(path).read_bytes()).hexdigest()

approved, total = numbers('lean', r'LEAN CHECKED .*?(\d+)/(\d+) sites Lean-certified')
assert numbers('build',r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual') == (approved,total,total-approved)
passed, tests = numbers('test', r': (\d+)/(\d+) passed')
assert tests == passed
vectors = [json.loads(row) for row in Path('oracle/vectors.jsonl').read_text().splitlines()]
cases = set(row[0] for row in vectors)
rust_tests, collector_tests = rust_counts("collect")
assert len(cases) == collector_tests == rust_tests+1
assert "harvest::fixtures_and_seed" in cases
assert json.loads((scratch / 'events.json').read_text()) == list(range(1,len(vectors)+1))
tags = Counter(row[1] for row in vectors)
batches = sum((n + 31)//32 for n in tags.values())
assert passed == batches + Path('private_tests.lsrk').read_text().count('pub fn test_gr_')
wasm, = numbers('wasm', r'(\d+) Wasm batches passed')
assert wasm == passed
reference = rust_counts('reference-secrets')
assert len(reference) == 2, reference
adapter = rust_counts('adapter')
internal = Path("oracle/adapter/internal.inc").read_text().count("#[test]")
boundaries = Path("oracle/adapter/boundaries.inc").read_text().count("#[test]")
assert adapter == [rust_counts('collect')[0]+internal, boundaries, *reference, boundaries], (adapter, reference)
assert required == json.loads((scratch/'skips.json').read_text())
assert numbers('adapter',r'(\d+) Rust replacements and (\d+) skipped K entries refused') == (len(ownership.files),len(required))
assert sha('ucd.lsrk') == sha(scratch/'ucd.lsrk')
fixtures = json.loads((root/'grants/tests/fixtures/grants.json').read_text())
assert tags['fixture'] == sum(len(x.get(k,[])) for x in fixtures for k in ['fs','nativeFs','fetch','websocket'])
mutants = Path('oracle/mutations.tsv').read_text().splitlines()
refused = re.findall(r'^(\d+) (\w+) FAIL test_gr_(\w+)_\d+: pilot=Ok\((\d+)\)',log('mutations'),re.M)
assert len(refused) == len(mutants)
for i,(number,tag,failed,event) in enumerate(refused,1):
    assert int(number)==i and tag==failed==mutants[i-1].split('\t')[-1]
    assert int(event)>0 and vectors[int(event)-1][1]==tag
files = ['local','presence','process','sha256','subsumes','windows_path','policy_parse','policy']
for name in files:
    original = (root/f'grants/src/{name}.rs').read_text()
    integrated = (scratch/f'integration/grants/src/{name}.rs').read_text()
    if name == 'policy':
        assert integrated.endswith(Path('oracle/adapter/engine.inc').read_text())
        assert 'gr_typed(' in integrated and 'fn compute_compile_policy_digest(' not in integrated
        continue
    if '#[cfg(test)]' in original:
        assert integrated.endswith(original[original.index('#[cfg(test)]'):])
integrated = (scratch/'integration/grants/src/lib.rs').read_text()
lib = (root/'grants/src/lib.rs').read_text()
assert 'url::Url::parse(' not in integrated and 'gr_position(' in integrated
assert lib[lib.index('#[cfg(test)]\nmod tests {'):] in integrated
for name in ['quoted_tests','policy_tests']:
    assert sha(root/f'grants/src/{name}.rs') == sha(scratch/f'integration/grants/src/{name}.rs')
direct = {name:int(n) for n,name in re.findall(r'^(\d+) (.+) matched$',log('direct'),re.M)}
assert len(direct)==12
assert direct['UTF-8 and SHA byte sequences'] >= 1_000_000
assert direct['Unicode scalars in initial and medial position'] == 0x110000 - 2048
assert direct['non-scalar refusals'] == 2048
assert direct['generated domain labels'] >= 0x110000 - 2048 - 128
typed,=numbers('adapter',r'(\d+) typed policy results matched')
assert typed==tags['policy']
public,=numbers('adapter',r'(\d+) public policy results matched')
assert public==len((scratch/'public.rust').read_bytes().splitlines())>0 and sha(scratch/'public.rust')==sha(scratch/'public.k')
origins,=numbers('adapter',r'(\d+) URL results matched')
url_data = json.loads((scratch/'urltestdata.json').read_bytes())
assert origins==sum(isinstance(v,dict) and isinstance(v.get('input'),str) for v in url_data)>0 and sha(scratch/'origins.rust')==sha(scratch/'origins.k')
groups = re.findall(r"^(\d+) generated (\w+) cases matched at seed (\d+)$", log("adapter"), re.M)
assert sorted(name for _,name,_ in groups)==sorted("origin path presence process grant policy".split())
generated = {name:int(n) for n,name,_ in groups}
assert min(generated.values())>=1_000_000 and len({seed for _,_,seed in groups})==1
data = dict(
    exact3_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f', compiler_pin=pin, compiler_sha256=os.environ['GR_LASER_HASH'],
    rustc=subprocess.check_output(['rustc','--version'],cwd=root,text=True).strip(),
    host=dict(system=platform.system(), arch=platform.machine(), macos=platform.mac_ver()[0]),
    command='./check.sh', source_sha256=sha(scratch/'grants.lsrk'),
    vectors_sha256=sha('oracle/vectors.jsonl'), ucd_sha256=sha('ucd.lsrk'),
    rungs={
        '1':dict(commands=['laser build grants.lsrk --target=native64 --release --lean --emit-abi native',
                           'laser verify grants.lsrk --lean --target=native64'],
                 approved=approved, residual=total-approved, sites=total,
                 base_files=base_files, scope='Joined library, residual runtime checks retained'),
        '2':dict(commands=['source oracle/collect.sh','python3 oracle/record.py','python3 oracle/build.py',
                           'grants-unicode and cmp ucd.lsrk','grants-oracle','laser test test.lsrk --target=native64','python3 oracle/wasm.py',
                           'python3 oracle/mutate.py'],
                 rust_tests=rust_tests, collector_tests=collector_tests, fixtures=len(fixtures),
                 fixture_flag_disagreements=log('collect').count('fixture differs:'),
                 test_files={prefix: sum(c.startswith(prefix+'::') for c in cases) for prefix in ['quoted_tests','policy::tests']},
                 vectors=len(vectors), events_by_tag=dict(sorted(tags.items())),
                 batches=batches, private_tests=passed-batches, tests_passed=passed,
                 arms=['Native -O3','ASan/UBSan','Pilot'], wasm32_tests_passed=wasm,
                 wasm32_lean_sites=numbers('wasm',r'LEAN (\d+)/(\d+)'),
                 mutations=len(mutants), rejected=len(refused),
                 first_failure_event_by_tsv_line=[int(m[-1]) for m in refused], extra_native_inputs=direct),
        '3':dict(commands=['clang -std=c11 -ffp-contract=off -O3 -c native/grants.c -o grants.o',
                           'source oracle/adapter/test.sh',
                           'cargo test --offline --locked --release --manifest-path "$GR_WORK/integration/Cargo.toml" --workspace'],
                 generated_cases=generated, grammar_seed=int(groups[0][2]),
                 grammar_sha256=sha("oracle/adapter/grammar.inc"),
                 checked_adapter_sha256=ownership.signature_manifest(),
                 skipped_k_entries_refused=required, rust_replacements_refused=ownership.files,
                 exact_grants=rust_counts('collect')[0], internal_adapter_tests=internal, additional_boundary_tests_per_implementation=boundaries, exact_secrets_unit=reference[0], exact_secrets_seeded=reference[1],
                 reference_exact_secrets=reference,
                 typed_policy_results=typed, public_policy_results=public, policy_tests=sum(c.startswith('policy::tests::') for c in cases),
                 url_inputs=origins, url_inputs_sha256=sha(scratch/"urltestdata.json"), replaced_modules=[x+'.rs' for x in files], quoted_tests=sum(c.startswith('quoted_tests::') for c in cases),
                 lib_redirects=['GrantSet::none','GrantSet::with','valid_name','PathPrefix::new','PathPrefix::covers','PathPrefix::fmt',
                    'GrantSet::parse','GrantSet::permits','GrantSet::map_fs','GrantSet::kv_scopes',
                    'GrantSet::kept_secrets','GrantSet::readable_env',
                    'Origin::new','HttpMethod::parse','HttpMethod::as_str','FetchTarget::admits_origin',
                    'Grant::admits','Grant::family_name','GrantSet::capability_specifiers',
                    'namespace_refusal','is_scheme_source','origin_of'],
                 remaining_rust='Rust API layout, constructors of empty storage, reads of published fields, transport and host callback invocation')
    })
(scratch/'evidence.json').write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n')
print('Recorded',len(vectors),'vectors,',len(refused),'refused mutations and',sum(adapter[:-1]),'integrated tests plus', adapter[-1], 'reference boundary tests.')
