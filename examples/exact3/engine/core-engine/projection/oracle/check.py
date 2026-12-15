from pathlib import Path as P
import json, os, platform, re, shutil, subprocess, sys

work = P(os.environ['TMPDIR'])
rust = P(os.environ['RUST_TREE']).resolve()
src = rust / 'engine/core-engine/src'
laser = os.environ['LASER']
abi = work / 'abi'
abi.mkdir(exist_ok=True)
commands = []

def run(*args, fail=False, cwd=None):
    cmd = list(map(str, args))
    desc = ' '.join(cmd).replace(str(work), '$TMPDIR').replace(laser, '$LASER')
    commands.append(desc)
    r = subprocess.run(cmd, text=True, cwd=cwd, capture_output=True)
    if fail and r.returncode and 'FAIL test_ce_' in r.stdout+r.stderr:
        return
    if fail or r.returncode:
        print(desc, r.stdout[-1800:], r.stderr[-1800:])
        raise RuntimeError('mutation escaped' if fail else 'failed')
    return r.stdout

def harvest():
    # Private method. Compare against the identical body in the linked test also.
    rs = (src/'publication/structure.rs').read_text()
    body = rs[rs.index('fn heaviest_increasing('):]
    (work/'stock.rs').write_text(body + P('oracle/order.rs').read_text() +
                                 'fn main(){print!("{}", cases());}\n')
    run('rustc', '--edition=2021', 'stock.rs', '-o', 'stock_order', cwd=work)
    data = run('./stock_order', cwd=work)
    check_vector('order', data)

def check_vector(name, data):
    path = P('oracle/'+name+'.jsonl')
    if '--record' in sys.argv:
        path.write_text(data)
    assert data and data == path.read_text(), name

def rows(name):
    return list(map(json.loads, P('oracle/'+name+'.jsonl').read_text().splitlines()))

def array(name, vals, ty='u32'):
    code = f'\tvar {name}: FixedArray[{ty},{max(1,len(vals))}]=fixed_new()\n'
    return code + ''.join(f'\t{name}[{j}]={v}\n' for j,v in enumerate(vals) if v)

def test(name, body):
    return f'\n@export_abi\npub fn test_ce_projection_{name}() -> bool:\n'+body

def order_tests():
    tests = P('oracle/order_test.lsrk').read_text()
    for i,(n,places,weights,bits) in enumerate(rows('order')):
        length = len(bits)
        body = array('p',places)+array('w',weights,'u64')+array('k',[7]*length,'u8')
        body += f'\tif ce_projection_stays(n: {n}, places: p.as_slice().take({length}), weights: w.as_slice().take({length}), edit keep: k.as_mut_slice().take_mut({length}))!=0: return false\n'
        body += ''.join(f'\tif k[{j}]!={v}: return false\n' for j,v in enumerate(bits))
        tests += test('order_'+str(i),body+'\treturn true\n')
    return tests

def source():
    return '\n'.join(P(f).read_text() for f in P('join.list').read_text().splitlines())

def build(text, report):
    path = work/'projection.lsrk'
    path.write_text(text)
    for target in ('native64','wasm32'):
        flags = ['--lean','--target='+target]
        info = json.loads(run(laser,'verify',path,*flags,'--json'))
        assert info['ok'] and info['lean_certify_ok']
        approved = info['lean_approved_sites']
        report[target] = dict(approved=approved,residual=info['lean_total_sites']-approved)
        outputs = ['--emit-abi',abi,'--static-lib',abi/'libprojection.a'] if target=='native64' else ['-o',work/'projection.wasm']
        run(laser,'build',path,*flags,'--release',*outputs)

def replay(name, text, cases, changes, quick=False):
    path = work/(name+'_test.lsrk')
    path.write_text(text+'\n'+cases)
    result = run(laser,'test',path)
    passed, total = map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
    assert passed==total>0
    if quick: return
    wasm = path.with_suffix('.wasm')
    run(laser,'build',path,'--lean','--release','--target=wasm32','-o',wasm)
    assert int(run('node','oracle/wasm.js',wasm))==total
    for label,(old,new) in changes.items():
        assert text.count(old)==1, old
        path.write_text(text.replace(old,new)+'\n'+cases)
        run(laser,'test',path,fail=True)
    path.write_text(text+'\n'+cases)
    print(name, total, 'per arm, mutations rejected',len(changes),flush=True)
    return dict(tests_per_arm=total, wasm=total, rejected=list(changes))

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def words(data):
    return literal(b''.join(x.to_bytes(8,'little') for x in data))

def images_tests():
    text=P('oracle/images_test.lsrk').read_text()
    for i,(data,pool,answer,actual) in enumerate(rows('image')):
        assert len(data)<=80
        text+=test('image_'+str(i),f'\treturn ce_projection_check_batch(raw: {words(data)}, pool: {literal(pool)}, expected: {words(actual)}, verdict: {answer})\n')
    return text

def flag_tests():
    text=P('oracle/flags_test.lsrk').read_text()
    seen=set()
    for i,(facts,answer) in enumerate(rows('flags')):
        row=tuple(facts),answer
        if row in seen: continue
        seen.add(row)
        text+=test('flag_'+str(i),array('f',facts)+f'\treturn ce_projection_flags(f.as_slice())=={answer}\n')
    return text

def suites():
    yield 'order',P('order.lsrk').read_text(),order_tests(),{
        'tie':('w>best.weight','w>=best.weight'),'weight':('q.weight+%weights[i]','weights[i]')}
    yield 'publication',P('publication.lsrk').read_text(),flag_tests(),{
        'editor':('flags=flags|facts[2]','flags=flags|facts[1]')}
    yield 'intrinsics',P('intrinsics.lsrk').read_text(),P('oracle/intrinsics_test.lsrk').read_text(),{
        'retire':('if op==2:', 'if op==3:')}
    yield 'image_sizes',P('vendor/base/006/text.lsrk').read_text()+'\n'+P('image_sizes.lsrk').read_text(),images_tests(),{
        'future':('row[1]>header[2]','row[1]>=header[2]'),
        'caption':('row[13]==0','row[13]!=0'),
        'source':('if not ce_projection_same(pool:, a: name','if ce_projection_same(pool:, a: name'),
        'finite':('bits<0x7f800000','bits<=0x7f800000')}

def main():
    quick='quick' in sys.argv
    k_only='k' in sys.argv
    base=P('vendor/base/006/text.lsrk')
    if not quick:
        newest=sorted(P('../../../base/snapshot').iterdir())[-1]
        assert base.read_bytes()==(newest/'text.lsrk').read_bytes()
        print('base text',newest.name,flush=True)
    if quick:
        for name,impl,cases,_ in suites():
            if len(sys.argv)==2 or name in sys.argv: replay(name,impl,cases,{},True)
        return
    report = dict(compiler=os.environ['LASER_PIN'],exact3=os.environ['EXACT3_PIN'],
                  host=platform.platform(),rustc=run('rustc','--version').strip(),commands=commands,
                  rungs={1:{},2:{},3:{}})
    if not k_only:
        from harvest import trace
        harvest()
        results=trace()
        assert all(not r['exit'] and r['passed'] for r in results), results
        report['harvest']=results
        for name in ['image','flags']:
            check_vector(name,(work/name).read_text())
    build(source(),report['rungs'][1])
    report['vectors']={name:len(rows(name)) for name in ['order','flags','image']}
    for name,impl,cases,mutations in suites():
        report['rungs'][2][name]=replay(name,impl,cases,mutations)
    if not k_only:
        import integrate
        report['rungs'][3]=integrate.run()
        P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        if any(x['exit'] for x in report['rungs'][3]['results'].values()): sys.exit(1)

if __name__=='__main__':
    main()
