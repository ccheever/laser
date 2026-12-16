"""Report only observed results. Failed commands and absent logs cannot promote a row."""
import ast, collections, csv, hashlib, json, os, platform, re, sys
from pathlib import Path

s = Path(os.environ['S'])
def log(name):
    p = s / (name + '.log')
    return p.read_text(errors='replace') if p.exists() else ''

def result(name, pattern):
    m = re.search(pattern, log(name))
    return list(map(int,m.groups())) if m else []

def tests(name):
    return list(map(int,re.findall(r'test result: ok. (\d+) passed',log(name))))

def suites(name):
    """(test binary, passed) for each completed suite, in log order."""
    binary, rows = '', []
    for line in log(name).splitlines():
        m = re.search(r'Running (?:unittests )?(\S+)|(Doc-tests \S+)', line)
        if m:
            binary = m.group(1) or m.group(2)
        m = re.search(r'test result: ok. (\d+) passed', line)
        if m:
            rows.append((binary, int(m.group(1))))
    return rows

def lean(name):
    nums = (result(name,r'(\d+)/(\d+) CheckIr sites approved by Lean') or
            result(name,r'LEAN (\d+)/(\d+)') or result(name,r'(\d+)/(\d+) sites Lean-certified'))
    if nums:
        return {'approved': nums[0], 'residual': nums[1]-nums[0]}

def parity(name):
    rows = re.findall(r': (\d+)/(\d+) passed',log(name))
    return {'passed':sum(int(x) for x,y in rows), 'total':sum(int(y) for x,y in rows),
            'batches':len(rows)}

def replay(name):
    pair = result(name,r'vectors (\d+) matched (\d+) failed')
    if pair:return {'matched':pair[0],'failed':pair[1]}

def shares(name, pattern):
    return {key: {'cases': int(n), 'answered': int(m)} for key, n, m in re.findall(pattern, log(name), re.M)}

def fuzz_declared():
    nums = result('fuzz-declared', r'fuzz_declared (\d+) matched (\d+) failed \(total (\d+), ok (\d+), err (\d+)\)')
    if nums:
        return {'matched': nums[0], 'failed': nums[1], 'total': nums[2], 'ok': nums[3], 'err': nums[4],
                'modes': shares('fuzz-declared', r'^mode (.+): (\d+) cases, (\d+) answered$'),
                'entity_keys': result('fuzz-declared', r'entity keys returned: (\d+)')}

def fuzz_url():
    nums = result('fuzz-url', r'fuzz_url (\d+) matched (\d+) failed \(total (\d+), url (\d+), wire_elv (\d+), table (\d+), table_ok (\d+)\)')
    if nums:
        return {'matched': nums[0], 'failed': nums[1], 'total': nums[2], 'url': nums[3], 'wire_elv': nums[4],
                'table': nums[5], 'table_ok': nums[6],
                'tables': shares('fuzz-url', r'^table (.+): (\d+) cases, (\d+) answered$'),
                'redirects_taken': result('fuzz-url', r'redirects taken: (\d+)')}

def fuzz_model():
    nums = result('fuzz-model', r'fuzz_model (\d+) matched (\d+) failed \(total (\d+)\)')
    if nums:
        rows = re.findall(r'^(.+): (\d+) cases, (\d+) answered, (\d+) refused, (\d+) failed, (\d+) Rust panics not compared$',
                          log('fuzz-model'), re.M)
        return {'matched': nums[0], 'failed': nums[1], 'total': nums[2],
                'entry_points': {name: {'cases': int(c), 'answered': int(a), 'refused': int(r), 'failed': int(f),
                                        'rust_panics': int(k)} for name, c, a, r, f, k in rows},
                'rust_panics': {k: int(n) for k, n in re.findall(r'^rust panicked, (.+): (\d+)$', log('fuzz-model'), re.M)},
                'one_sided': 'one-sided entry points' in log('fuzz-model')}

def checksum(p):
    return hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else None

def observed(name):
    return {int(k):int(n) for k,n in re.findall(r'^op (\d+) (\d+) matched 0 failed',log(name),re.M)}

def selected(name):
    # Only accept completed laser test batches. Inspect the generated vector IDs.
    ids=set()
    for file,n,m in re.findall(r'3-arm parity test (.+?): (\d+)/(\d+) passed',log(name)):
        p=Path(file)
        if p.parent!=s or not p.exists() or n!=m:continue
        text=p.read_text()
        tests=re.findall(r'^pub fn test_loc_vector_(\d+)\(',text,re.M)
        found=re.findall(r'^  if loc_compare\(.*\)!=0: return (\d+)$',text,re.M)
        if len(tests)==int(m):
            ids.update(int(i)-1 for i in found)
    return ids

def loans(name):
    return {'replay':replay(name+'-loans'), 'retries':result(name+'-loans',r'capacity retries (\d+)')}

pin = os.environ.get('K_PIN')
if not pin and os.environ.get('KPORT') and (Path(os.environ['KPORT'])/'compiler-pin').is_file():
    pin = (Path(os.environ['KPORT'])/'compiler-pin').read_text().strip()
if not pin:
    raise SystemExit('Set K_PIN to the compiler revision')
source = s/'location.lsrk'
r1 = {'commands':['python3 ../base/refresh.py vendor/base','bash oracle/build.sh','laser verify location.lsrk --target=native64 --lean',
                  'laser build location.lsrk --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 --release --lean'],
      'base_snapshot':[line[line.index('vendor/base'):] if 'vendor/base' in line else line
                       for line in log('base').strip().splitlines()],
      'native64':lean('build'),'verify':lean('verify'),'wasm32':lean('wasm'),'forced':lean('forced')}
r2 = {'commands':['bash oracle/harvest.sh','python3 oracle/corpus.py','./replay vectors.bin all',
                  'laser build location.lsrk --target=native64 --release --lean --force-all-checks --emit-abi forced',
                  'clang -O0 -ffp-contract=off -fsanitize=address,undefined -fno-sanitize-recover=all + forced-check vectors.bin',
                  'node oracle/wasm.js location.wasm vectors.bin','laser test location.lsrk --target=native64',
                  'python3 oracle/three.py focused','python3 oracle/three.py url','python3 oracle/mutate.py',
                  'bash oracle/link.sh probe && ./probe',
                  'bash oracle/link.sh fuzz_declared && ./fuzz_declared 9000000',
                  'bash oracle/link.sh fuzz_model && ./fuzz_model 1000000',
                  'bash oracle/link.sh fuzz_url && ./fuzz_url 11000000 2000000 13000000',
                  './replay loans.bin','./forced-check loans.bin','node oracle/wasm.js location.wasm loans.bin'],
      'committed_vectors':result('corpus',r'(\d+) committed mutation vectors'),
      'committed_vectors_sha256':checksum(Path('oracle/mutation-vectors.gz')),
      'workspace_probes':{name:loans(name) for name in ('native','forced','wasm')},
      'native':replay('native-replay'),'forced':replay('forced-replay'),'wasm':replay('wasm-run'),
      'fuzz_declared':fuzz_declared(),'fuzz_model':fuzz_model(),'fuzz_url':fuzz_url(),
      'by_operation':observed('native-replay'),'wasm_tests':result('wasm-run',r'(\d+) Wasm tests passed'),
      'existing_k_tests':parity('test'),'focused':parity('three'),'url':parity('url'),
      'probes':log('probe').splitlines(),'mutations_refused':re.findall('^REFUSED (\\S+)',log('mutations'),re.M)}
expected_suites = [n for n in tests('rust') if n] + [n for n in tests('debug') if n]
skip_k_refused = re.findall(r'^REFUSED (\S+)', log('skip-k'), re.M)
r3 = {'commands':['bash oracle/adapter/check.sh','cargo test --offline --locked --release -p exact-location -p exact-route',
                  'cargo test --offline --locked -p exact-location','bash oracle/adapter/skip_k.sh'],
      'expected_suite_counts':expected_suites,
      'positive_suite_counts':[n for b,n in suites('adapter') if n and 'k_reason_serde' not in b],
      'reason_serde_through_k':[n for b,n in suites('adapter') if 'k_reason_serde' in b],
      'skip_k_refused':skip_k_refused,
      'scope':'Public runtime operations in a scratch copy. Rust representations, const policy conversion, Clone, Debug and comparison derives, test generators and custom trait implementations remain Rust.'}
r3['passed']=(bool(expected_suites) and r3['positive_suite_counts']==expected_suites and
              'test result: FAILED' not in log('adapter') and r3['reason_serde_through_k']==[1,1] and
              set(skip_k_refused)=={'skip-k-location','skip-k-route','skip-k-stack','skip-k-reason-serde'})
counts=r2['by_operation']
from three import vectors
focused_ids=selected('three')
url_ids=selected('url')
focused=collections.Counter()
pilot=collections.Counter()
url_expected=set()
if counts:
    for i,v in enumerate(vectors()):
        if v[0]<=10: url_expected.add(i)
        if i in focused_ids: focused[v[0]]+=1
        if i in focused_ids or i in url_ids: pilot[v[0]]+=1
r2['focused_by_operation']=focused
r2['url']['vectors']=len(url_ids)
r2['url']['complete']=bool(url_expected) and url_expected==url_ids
complete_ops={op for op,n in counts.items() if pilot[op]==n}
r2['operations_with_complete_pilot_replay']=sorted(complete_ops)
r2['distinct_pilot_vectors']=sum(pilot.values())
r2['full_three_arm']=bool(counts) and len(complete_ops)==len(counts)
r2['limit']='Pilot has 5,000,000 fuel per test. Only the operation sets listed above have complete Pilot replay.'
expected = ast.literal_eval(Path('oracle/mutate.py').read_text().split('changes=')[1].split('def subset')[0].strip())
r2['mutation_count']=len(expected)
fd = r2['fuzz_declared']
fu = r2['fuzz_url']
checks=bool(counts) and all(r2[k]=={'matched':sum(counts.values()),'failed':0} for k in ['native','wasm','forced'])
# A million generated cases for every entry point, each of which answered some.
million=1000000
checks=checks and bool(fd) and fd['failed']==0 and fd['matched']==fd['total'] and len(fd['modes'])==9
checks=checks and bool(fd) and all(x['cases']>=million and x['answered']>0 for x in fd['modes'].values())
checks=checks and bool(fu) and fu['failed']==0 and fu['matched']==fu['total'] and len(fu['tables'])==13
checks=checks and bool(fu) and fu['url']>=11*million and fu['wire_elv']>=2*million
checks=checks and bool(fu) and all(x['cases']>=million and x['answered']>0 for x in fu['tables'].values())
fm=r2['fuzz_model']
checks=checks and bool(fm) and fm['failed']==0 and fm['matched']==fm['total'] and not fm['one_sided'] and len(fm['entry_points'])==12
checks=checks and bool(fm) and all(x['failed']==0 and (x['cases']>=million or name=='Reason::serialize')
                                   for name,x in fm['entry_points'].items())
checks=checks and all(x['replay']=={'matched':4,'failed':0} and x['retries'] and x['retries'][0]>0
                      for x in r2['workspace_probes'].values())
checks=checks and set(r2['mutations_refused'])=={m[0] for m in expected}
build_ok=all(r1[k] for k in ['native64','verify','wasm32'])
data={'rust_pin':'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f','compiler_pin':pin,
      'rustc':log('rustc').strip(),'host':platform.platform(),'machine':platform.machine(),'check_exit':int(sys.argv[1]),
      'rust_commands':['rustc --version','cargo test --offline --locked --release -p exact-location -p exact-route','cargo test --offline --locked -p exact-location'],
      'rust_release':tests('rust'),'rust_debug':tests('debug'),'vectors_sha256':checksum(s/'vectors.bin'),
      'workspace_probes_sha256':checksum(s/'loans.bin'),'joined_k_sha256':checksum(source),'rungs':{'1':r1,'2':r2,'3':r3},'coverage':{}}
eligible={'url':set(range(11)), 'entity':{31,33,34,35,36},'redirect':{23,24}}
for row in csv.DictReader(open('coverage.csv')):
    path=row['rust_path']
    level=int(build_ok)
    ops=eligible.get(Path(path).stem)
    if level and checks and ops and ops<=complete_ops and data['check_exit']==0:
        level=3 if r3['passed'] and Path(path).stem!='entity' else 2
    data['coverage'][path]=min(level,int(row['rung']))
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
