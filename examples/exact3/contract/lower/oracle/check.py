"""Rebuild in scratch. Prior evidence is never read by the checks."""
from pathlib import Path
from inventory import audit
from tool_identity import identity, require_unchanged
from base_snapshots import audit_base
from parity_report import parity_report
from join import import_records, library
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

src = Path(__file__).resolve().parent.parent
oracle = src / 'oracle'
env = os.environ
tree = Path(env['RUST_TREE']).resolve()
inventory = audit(src, tree)
inventory["base"] = audit_base(src)
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='lower.', dir=target))
# The CLI gallery explicitly checks a fixture outside Cargo's target.
# Preserve the standalone params driver's fixture root before nesting builds.
env.setdefault('CL_FIXTURE_ROOT', env.get('TMPDIR') or str(target.parent))
env['TMPDIR'] = str(work)
env['K_ABI'] = str(work / 'abi')
laser = env['LASER']
bench = sys.argv[1:] == ['bench']
only_groups = sys.argv[1:] == ['joined']
only_adapter = sys.argv[1:] == ['adapter']
only_shared = sys.argv[1:] == ['shared']
only_foundation = sys.argv[1:] == ['foundation']
if not (bench or only_groups or only_adapter or only_shared or only_foundation) and sys.argv[1:]:
    sys.exit('usage: ./check.sh [build|bench|joined|adapter|shared|foundation]')
print('scratch', work, flush=True)
initial=identity()
print('compiler',initial['pins']['laser'],initial['compiler_sha256'],
      'checker',initial['checker_sha256'],flush=True)

def run(*args, cwd=work, log='command', success=True):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work / (log + '.log')).write_text(p.stdout)
    if log.startswith('group_'):
        require_unchanged(initial, log)
    if success and p.returncode:
        print(p.stdout[-4000:])
        sys.exit(f'{log} failed ({p.returncode})')
    return p

def run_adapter():
    print('Running unmodified Rust test suites through the K library',flush=True)
    print(run(sys.executable,oracle/'adapter/run.py',log='adapter').stdout,flush=True)
    integration=json.loads((work/'integration.json').read_text())
    overlay = json.loads((work/'overlay.json').read_text())
    rust_files = sorted(path for path in overlay if path.endswith('.rs'))
    return dict(adapter='python3 oracle/adapter/run.py in scratch after building libcombined.a',
                overlay_sha256=overlay,
                stock=json.loads((work/'stock.json').read_text()),
                probe_sha256=json.loads((work/'probes.json').read_text()),
                library='combined.lsrk',
                replaced=[path for path in rust_files if (tree/path).is_file()],
                added=[path for path in rust_files if not (tree/path).is_file()],
                suites=integration)

if only_adapter or only_shared:
    from groups import assemble, build_join
    combined = build_join(run,work,laser,*assemble())
    require_unchanged(initial, 'joined build')
    # Preserve the verified library even when the subsequent Rust overlay fails.
    result = dict(**initial, inventory=inventory, combined=combined,
                  scope='Shared sibling tests and joined native and Wasm builds. No Rust suites.')
    (work/'shared.json').write_text(json.dumps(result,indent=2)+'\n')
    print('Shared service report',work/'shared.json',flush=True)
    if only_shared:
        sys.exit(0)
    result = dict(**initial, inventory=inventory, combined=combined, rung3=run_adapter(),
                  scope='Record imports, joined library and adapter only. Group and foundation drivers excluded.')
    require_unchanged(initial, 'adapter')
    (work/'adapter.json').write_text(json.dumps(result,indent=2)+'\n')
    print('Targeted adapter report', work/'adapter.json', flush=True)
    sys.exit(0)

if not bench and not only_foundation:
    from groups import check
    combined = check(run,work,laser)
    require_unchanged(initial, 'joined build')
    failed_groups = '\n'.join(combined['failures'])
    if only_groups:
        sys.exit(failed_groups or 0)
    if failed_groups:
        print(failed_groups, flush=True)

def driver(name, *extra):
    shutil.copyfile(oracle / (name+'.rs'), work / (name+'.rs'))
    run('rustc', '--edition=2024', '-O', '-C', 'panic=abort', work/(name+'.rs'),
        *deps, *extra, '-o', work/name, cwd=tree, log=name+'_compile')

cargo = ['cargo', 'build', '--offline', '--locked', '--release', '-p', 'contract-lower',
         '-p', 'contract-syntax', '-p', 'exact-kernel-style']
run(*cargo, cwd=tree, log='reference')
deps = []
for d in [target / 'release/deps', *sorted(target.glob('release/build/*/*/out'))]:
    if d.is_dir():
        deps.extend(['-L', f'dependency={d}'])
for name in ['contract_lower', 'contract_syntax', 'exact_kernel_style']:
    deps.extend(['--extern', f'{name}={target}/release/lib{name}.rlib'])

shutil.copyfile(src/'foundation/operand.lsrk', work/'operand.lsrk')
shutil.copyfile(src/'types.lsrk', work/'types.lsrk')
# Also compile the production operand module unchanged against its sibling.
run(laser, 'build', 'operand.lsrk', '--release', '--lean', '--static-lib', 'liboperand.a', log='import')
source = import_records(library())
(work/'lower.lsrk').write_text(source)
verify = run(laser,'verify','lower.lsrk','--lean',log='lean').stdout
approved, sites = map(int, re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
print('Lean', approved, '/', sites, flush=True)
run(laser,'build','lower.lsrk','--release','--lean','--static-lib','liblower.a',
    '--emit-abi','abi',log='native')
if bench:
    from adapter.rom import tables
    (work/'rom.rs').write_text(tables())
    driver('bench', '-L', work, '-l', 'static=lower')
    print(run('/usr/bin/time','-f','peak_rss_kib=%M','./bench',log='bench').stdout)
    sys.exit(0)

shutil.copyfile(tree/'contract/lower/src/error.rs', work/'error.rs')
shutil.copyfile(tree/'contract/lower/src/warning_rank.rs', work/'warning_rank.rs')
shutil.copyfile(tree/'contract/lower/src/style_names.rs', work/'style_names.rs')
from generate import generate
generated = generate(work, oracle, driver, run)
driver('vectors')
raw = run('./vectors', log='vectors').stdout
from replay import cases, replay
if (oracle/'vectors.tsv').read_text()!=raw:
    sys.exit('oracle drift, inspect scratch vectors.log')
def parity(code, name, success=True):
    (work/(name+'.lsrk')).write_text(code)
    if success: return run(laser,'test','--json',name+'.lsrk',log=name)
    return run(laser,'test',name+'.lsrk',log=name,success=False)
parity_source=source+replay(cases)
parity_log=parity_report(parity(parity_source,'parity').stdout,'parity.lsrk',
                         re.findall(r'^pub fn (test_cl_\w+)\(',parity_source,re.M))
print(parity_log, flush=True)
passed, total = map(int,re.search(r'(\d+)/(\d+) passed',parity_log).groups())
assert passed==total and total>0 and '3-arm parity' in parity_log
mutations = [
    ('operand','width!=16','width!=7'),
    ('operand','if result.len<1: return 2','if result.len<1: return 5'),
    ('display','span.len!=5','span.len>5'),
    ('display','row.len<9 or id.len>data.len or message.len>data.len-id.len: return 2',
               'row.len<9 or id.len>data.len or message.len>data.len-id.len: return 5'),
    ('display','if status!=1: return CL_NONE', 'if status!=1: return 1'),
    ('display','if not cl_text(id) or not cl_text(message): return CL_NONE\n  var n=cl_decimal',
               'if not cl_text(id): return CL_NONE\n  var n=cl_decimal'),
    ('merge','if count>=order.len: return CL_NONE\n  order[count]=i','if count>=order.len: return count\n  order[count]=i'),
    ('merge','or split>size', 'or split>=size'),
    ('merge','a.line!=b.line or a.col!=b.col','a.line!=b.line'),
    ('merge','or a.line!=b.line or','or'),
    ('merge','if not cl_same(a: ai.tail','if cl_same(a: ai.tail'),
    ('merge','return cl_same(a: am.tail','return not cl_same(a: am.tail'),
    ('keep','if rows.len%9!=0: return CL_NONE','if rows.len%9!=0: return 0'),
    ('line','if ends.len==0 or not cl_text(close): return CL_NONE','if ends.len==0 or not cl_text(close): return 0'),
    ('line','if start!=sites.len: return CL_NONE','if start!=sites.len: return 0'),
    ('line','if not cl_text(said): return CL_NONE','if not cl_text(said): return 0'),
    ('press','if not cl_text(name): return CL_NONE\n  let scale', 'if not cl_text(name): return 0\n  let scale'),
    ('rank','if not cl_text(id) or not cl_text(message): return CL_NONE\n  if cl_warning_rank_web_only',
            'if not cl_text(id) or not cl_text(message): return 0\n  if cl_warning_rank_web_only'),
    ('lookup','h&511','h&255'),
    ('lookup','if same: return stored-1','if same: return stored'),
    ('lookup','filtercss CSS Filter Effects 1','filtercss CSS Filter Effects 2'),
    ('rename','-exact-clock(', '-exact-clock)'),
    ('token','c==35 or c==45', 'c==32 or c==45'),
    ('token','word[word.len-1]==40','word[word.len-1]==41'),
    ('token','if cl_style_author_name(rows[j]): return false','if cl_style_author_name(rows[j]): return true'),
    ('token','c+32','c+31'),
    ('token','if cl_style_url(s:, at:):','if false:'),
    ('token','or cl_style_url(s:, at: end)','or false'),
    ('token','if i==17: return cl_style_has','if i==16: return cl_style_has'),
    ('press','and n<=0.0','and n<0.0'),
    ('press','n>=0.0 and n<=1.0','n>=0.0 and n<1.0'),
    ('press','if scale:', 'if scale and not opacity:'),
    ('display','row[4+i]=span[i]','row[4+i]=0'),
    ('display','part: b" ["','part: b" ("'),
    ('limit','local past the 65535','local past the 65536'),
    ('merge','a.source_id!=b.source_id','a.end_col!=b.end_col'),
    ('merge','if count==CL_NONE or count>=limit: return count\n  for i in split','if count==CL_NONE or count>limit: return count\n  for i in split'),
    ('merge','for i in split..<size:', 'for i in size..<size:'),
    ('keep','if count==20:', 'if count==19:'),
    ('rank','b"lower-symbol-alias"','b"lower-alias"'),
    ('rank','b"lower-swipe-wiring"','b"lower-swipe"'),
    ('rank','b") and "', 'b") or "'),
    ('rank','b" blank on web too"', 'b"blank on web too"'),
    ('rank','b"style-undrawn"', 'b"style-drawn"'),
    ('rank','or not message.eq_at', 'or message.eq_at'),
    ('line','if ends.len>3:', 'if ends.len>2:'),
    ('line','if i<3:', 'if i<2:'),
    ('line','if json: return n','if not json: return n'),
    ('line','says how to repair each','says how to repair all'),
    ('line',"says each token's repair","says one token's repair"),
    ('identity','0x100000001b3','0x100000001b5'),
    ('identity','contract-lower 0.1.0','contract-lower 0.1.1'),
    ('operand','n>maximum','n>=maximum'),
    ('operand','maximum=255','maximum=254'),
    ('operand','maximum=4294967295','maximum=4294967294'),
    ('operand','maximum=18446744073709551615','maximum=18446744073709551614'),
    ('local','as_u64(count)+1','as_u64(count)+2'),
    ('local','0xffffffff00000000|as_u64(count)','0xffffffff00000000|0'),
]
for i,(tag,old,new) in enumerate(mutations):
    assert source.count(old)==1,old
    p = parity(source.replace(old,new)+replay([tag]),'mut'+str(i),False)
    if not p.returncode or 'FAIL test_cl_' not in p.stdout:
        sys.exit(f'mutation {old} not refused by replay: {p.stdout[:700]}')
print(len(mutations),'mutations refused')
run(laser,'build','lower.lsrk','--release','--lean','--target=wasm32',
    '--wasm-export','laser_cl_compiler_identity','--wasm-export','laser_cl_next_local',log='wasm')
suite=(work/'parity.lsrk').read_text().replace('pub fn test_cl_', '@export_abi\npub fn test_cl_')
(work/'suite.lsrk').write_text(suite)
entrypoints=re.findall(r'^pub fn (test_cl_\w+)\(',suite,re.M)
assert len(entrypoints)==total
wasm=run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
         *[x for name in entrypoints for x in ('--wasm-export','laser_'+name)],log='wasm_suite').stdout
wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
print(run('node',oracle/'wasm.js',str(total),log='wasm_run').stdout,flush=True)
require_unchanged(initial, 'foundation')
ev = dict(**initial, inventory=inventory, host=platform.platform(), rust=run('rustc','--version',cwd=tree).stdout.strip(),
          source_sha256=hashlib.sha256(source.encode()).hexdigest(),
          vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
          rung1=dict(commands=['laser verify lower.lsrk --lean',
                     'laser build lower.lsrk --release --lean --static-lib liblower.a --emit-abi abi',
                     'laser build operand.lsrk --release --lean --static-lib liboperand.a',
                     'laser build lower.lsrk --release --lean --target=wasm32 --wasm-export laser_cl_compiler_identity --wasm-export laser_cl_next_local',
                     'laser build suite.lsrk --target=wasm32 --release --lean --wasm-export laser_test_cl_* (one flag per test)',
                     'node oracle/wasm.js '+str(total)], approved=approved, residual=sites-approved, wasm_calls=3),
          rung2=dict(commands=[' '.join(cargo),'rustc -O vectors.rs (see oracle/check.py)',
                               './vectors','laser test parity.lsrk','laser test mutN.lsrk'],
                     generated=generated, tests=passed, vectors={t:len(v) for t,v in cases.items()},
                     mutations_refused=len(mutations),
                     wasm_tests=total,wasm_approved=wa,wasm_residual=wt-wa))
if only_foundation:
    ev['scope']='Foundation only. Group drivers, joined library and adapter excluded.'
    (work/'foundation.json').write_text(json.dumps(ev,indent=2)+'\n')
    print('Foundation report',work/'foundation.json',flush=True)
    sys.exit(0)
ev.update(combined=combined, rung3=run_adapter())
require_unchanged(initial, 'foundation and adapter')
report = json.dumps(ev,indent=2)+'\n'
if failed_groups:
    (work/'partial.json').write_text(report)
    sys.exit(failed_groups)
(src/'evidence.json').write_text(report)
