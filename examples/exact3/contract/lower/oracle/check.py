"""Rebuild in scratch. Prior evidence is never read by the checks."""
from pathlib import Path
from inventory import audit
from join import library
import collections, csv, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

src = Path(__file__).resolve().parent.parent
oracle = src / 'oracle'
env = os.environ
tree = Path(env['RUST_TREE']).resolve()
inventory = audit(src, tree)
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='lower.', dir=target))
env['TMPDIR'] = str(work)
env['K_ABI'] = str(work / 'abi')
laser = env['LASER']
bench = sys.argv[1:] == ['bench']
if not bench and sys.argv[1:]:
    sys.exit('usage: ./check.sh [bench]')
print('scratch', work, flush=True)
pins = dict(exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
            laser='dc92ac9bdf9c69cb80b57c2959c232341494323a')
if 'KPORT' in env:
    for key, name in [('laser', 'compiler-pin'), ('exact3', 'exact3-pin')]:
        assert (Path(env['KPORT']) / name).read_text().strip() == pins[key]
def run(*args, cwd=work, log='command', success=True):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work / (log + '.log')).write_text(p.stdout)
    if success and p.returncode:
        print(p.stdout[-4000:])
        sys.exit(f'{log} failed ({p.returncode})')
    return p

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
# Native record import is checked independently of the single-module wasm build.
run(laser, 'build', 'operand.lsrk', '--release', '--lean', '--static-lib', 'liboperand.a', log='import')
source = library()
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
driver('vectors')
raw = run('./vectors', log='vectors').stdout
def lit(x):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(x))+'"'
def call(name, labels, vals):
    assert len(labels.split())==len(vals)
    return 'cl_replay_'+name+'('+', '.join(k+': '+v for k,v in zip(labels.split(),vals))+')'
cases = collections.defaultdict(list)
for row in csv.reader(raw.splitlines(), delimiter='\t'):
    tag, *args = row
    if tag == 'identity':
        test = f'cl_compiler_identity()=={args[0]}'
    elif tag == 'operand':
        w, n, status, value = args
        test = f'cl_operand(n: {n}, width: {w}, edit result: buf.as_mut_slice())=={status} and buf[0]=={value}'
    elif tag == 'local':
        before, at, after = map(int,args)
        test = f'cl_next_local({before})=={at<<32|after}'
    elif tag in ('keep','merge'):
        data, rows, split, limit, want = args
        test=call('order','data encoded want split limit keep',[lit(data),lit(rows),lit(want),split,limit,str(tag=='keep').lower()])
    elif tag=='rank':
        test=call(tag,'id message rank web info site close',[lit(args[0]),lit(args[1]),*args[2:]])
    elif tag in ('display','limit','line'):
        func,labels={'display':('diag','id msg attrs text expected'),'limit':('limit','id message'),
                     'line':('line','close sites indices expected')}[tag]
        test=call(func,labels,list(map(lit,args)))
    elif tag=='lookup':
        test=call(tag,'name index entry',[lit(args[0]),args[1],lit(args[2])])
    elif tag=='rename':
        test=call(tag,'index pair',[args[0],lit(args[1])])
    elif tag=='token':
        test=f'cl_style_names_renamed_token(value: {lit(args[0])}, rows: {lit(args[1])})=={args[2]}'
    elif tag=='press':
        test=call(tag,'rows bits name expected',[lit(args[0]),args[1],lit(args[2]),lit(args[3])])
    else:
        raise ValueError(row)
    cases[tag].append('  if not ('+test+'): return false\n')
def replay(tags):
    body = (oracle/'replay.lsrk').read_text() + (oracle/'refusal.lsrk').read_text()
    for tag in tags:
        for i in range(0,len(cases[tag]),12):
            body += f'\npub fn test_cl_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            if tag == 'operand':
                body += '  var buf: FixedArray[u64,1]=fixed_new()\n'
            body += ''.join(cases[tag][i:i+12])+'  return true\n'
    return body
def parity(code, name, success=True):
    (work/(name+'.lsrk')).write_text(code)
    return run(laser,'test',name+'.lsrk',log=name,success=success)
parity_log = parity(source+replay(cases),'parity').stdout
print(parity_log, flush=True)
passed, total = map(int,re.search(r'(\d+)/(\d+) passed',parity_log).groups())
assert passed==total and total>0 and '3-arm parity' in parity_log
vectors = oracle/'vectors.tsv'
if vectors.read_text()!=raw:
    sys.exit('oracle drift, inspect scratch vectors.log')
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
print('Running unmodified Rust test suites through the K library',flush=True)
print(run(sys.executable,oracle/'adapter/run.py',log='adapter').stdout,flush=True)
integration=json.loads((work/'integration.json').read_text())
ev = dict(pins=pins, inventory=inventory, host=platform.platform(), rust=run('rustc','--version',cwd=tree).stdout.strip(),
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
                     tests=passed, vectors={t:len(v) for t,v in cases.items()},
                     mutations_refused=len(mutations),
                     wasm_tests=total,wasm_approved=wa,wasm_residual=wt-wa),
          rung3=dict(adapter='python3 oracle/adapter/run.py in scratch after building liblower.a',
                     replaced=['contract/lower/src/'+f.name for f in sorted((oracle/'adapter').glob('*.rs'))],
                     suites=integration))
(src/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
