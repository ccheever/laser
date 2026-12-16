from pathlib import Path as P
import providers
import json, os, platform, re, shutil, subprocess, sys

work = P(os.environ['TMPDIR'])
rust = P(os.environ.get('RUST_TREE', '.')).resolve()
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
    return providers.providers()+providers.routes()+join(P('join.list').read_text().splitlines())

def join(files):
    return '\n'.join(line for f in files for line in P(f).read_text().splitlines() if not line.startswith('from "'))

def build(text, report):
    owner=work/'ledger.lsrk'
    owner.write_text(providers.ledger())
    run(laser,'build',owner,'--owner','CeProjectionEpoch','--symbol-prefix','ce_projection_epoch_','--release','--lean','--emit-abi',abi,'--static-lib',abi/'libledger.a')
    path = work/'projection.lsrk'
    path.write_text(text)
    for target in ('native64','wasm32'):
        flags = ['--lean','--target='+target]
        info = json.loads(run(laser,'verify',path,*flags,'--json'))
        assert info['ok'] and info['lean_certify_ok']
        approved = info['lean_approved_sites']
        report[target] = dict(approved=approved,residual=info['lean_total_sites']-approved)
        outputs = ['--emit-abi',abi,'--static-lib',abi/'libprojection.a'] if target=='native64' else ['-o',work/'projection.wasm']
        build_flags=['--owner','CeProjectionSizes','--lean'] if target=='native64' else flags
        run(laser,'build',path,*build_flags,'--release',*outputs)

def complete(path,cases,report):
    assert report['test_report_version']==2 and report['ok']
    assert report['entry_errors']==report['failed']==0
    entry,=report['entries']
    assert entry['path']==str(path) and entry['status']=='complete'
    expected=re.findall(r'^pub fn (test_ce_\w+)\(',cases,re.M)
    assert all(t['status']=='passed' for t in entry['tests'])
    assert sorted(t['name'] for t in entry['tests'])==sorted(expected)
    assert report['passed']==len(expected)>0
    return len(expected)

def replay(name, text, cases, changes, quick=False):
    path = work/(name+'_test.lsrk')
    path.write_text(text+'\n'+cases)
    result = run(laser,'test',path,'--json','--native-timeout-ms','3600000')
    total = complete(path,cases,json.loads(result))
    if quick: return
    wasm = path.with_suffix('.wasm')
    run(laser,'build',path,'--lean','--release','--target=wasm32','-o',wasm)
    assert int(run('node','oracle/wasm.js',wasm))==total
    for label,(old,new) in changes.items():
        print('seeding',name,label,flush=True)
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

def structure_tests():
    text=P('oracle/structure_test.lsrk').read_text()
    for i,(slots,p,h) in enumerate(rows('splice')):
        body=array('slots',slots)+array('parts',[0]*len(slots))+array('held',[0]*len(slots))
        body+=f'\tlet size=ce_projection_splice(slots: slots.as_slice().take({len(slots)}), edit parts: parts.as_mut_slice(), edit held: held.as_mut_slice())\n'
        body+=f'\tif size!={len(p)+(len(h)<<32)}: return false\n'
        for name,values in [('parts',p),('held',h)]:
            body+=''.join(f'\tif {name}[{j}]!={x}: return false\n' for j,x in enumerate(values))
        text+=test('splice_'+str(i),body+'\treturn true\n')
    for i,(u,s,h,f,n,order) in enumerate(rows('change')):
        body=array('u',u)+array('s',s)+array('h',h)+array('f',f)+array('o',[0]*len(order))
        body+=f'\tif ce_projection_change(updates: u.as_slice().take({len(u)}), starts: s.as_slice().take({len(s)}), index: h.as_slice().take({len(h)}), fresh: f.as_slice().take({len(f)}), count: {n}, edit order: o.as_mut_slice())!=0: return false\n'
        body+=''.join(f'\tif o[{j}]!={x}: return false\n' for j,x in enumerate(order))
        text+=test('change_'+str(i),body+'\treturn true\n')
    return text

def walk_tests():
    text=P('oracle/walk_test.lsrk').read_text()
    for i,(nodes,edges,roots,nav,order) in enumerate(rows('walk')):
        assert len(nodes)<=768 and max(len(edges),len(roots))<=128
        text+=test('walk_'+str(i),f'\treturn ce_projection_replay_walk(a: {words(nodes)}, b: {words(edges)}, c: {words(roots)}, nav: {str(nav).lower()}, want: {words(order)})\n')
    return text

def suites():
    yield 'media',providers.providers()+join(['vendor/base/007/text.lsrk','image_sizes.lsrk','media.lsrk']),P('oracle/media_test.lsrk').read_text(),{
        'reader':('after!=before','after==before'),
        'child':('as_u64(r.count)!=ranges','as_u64(r.count)==ranges')}
    import built_cases
    yield 'built',providers.providers()+join(['vendor/base/007/text.lsrk','structure.lsrk','candidate.lsrk','built.lsrk']),built_cases.cases(array,test),{
        'first':('if ce_projection_before(a:place,b:best):','if not ce_projection_before(a:place,b:best):'),
        'changed_key':('if rows[j+3]==0:', 'if rows[j+3]!=0:')}
    yield 'visits',providers.providers()+providers.routes()+join(['walk.lsrk','visits.lsrk']),P('oracle/visits_test.lsrk').read_text(),{
        'url':('output[i*4]=span.first','output[i*4]=span.count'),
        'pushed':('rows[lo].pushed','rows[lo].route'),
        'install':('actions[n]=stage.rows','actions[n]=stage.items')}
    yield 'ledger',providers.ledger(),P('oracle/ledger_test.lsrk').read_text(),{
        'accept':('id:,accepted:)','id:,accepted: not accepted)'),
        'base':('view.last-1).children==1','view.last-1).children==2')}

    yield 'gaps',join(['vendor/base/007/text.lsrk','order.lsrk','structure.lsrk','candidate.lsrk','gaps.lsrk']),P('oracle/gaps_test.lsrk').read_text(),{
        'm7':('as_u64(parents[r])*2+1','as_u64(parents[r])*2'),
        'm11':('if (tag&2)==0:', 'if false:'),
        'heavy':('weights[i]=1+as_u64(came)','weights[i]=1'),
        'gap':('a!=before or b!=after','a!=before and b!=after'),
        'event':('if created[part+j]==0','if created[part+j]!=0')}
    yield 'candidate',P('vendor/base/007/text.lsrk').read_text()+'\n'+P('candidate.lsrk').read_text(),P('oracle/candidate_test.lsrk').read_text(),{
        'm4':('>2139095040:', '>2139095041:'),
        'menu':('dst[i]=58','dst[i]=59'),
        'changed':('a==b or ((a|b)', 'a!=b or ((a|b)'),
        'stable':('a.ordinal<b.ordinal','a.ordinal>b.ordinal')}
    yield 'companion',P('companion.lsrk').read_text(),P('oracle/companion_test.lsrk').read_text(),{
        'role':('result[3]=a+1','result[3]=a'),
        'retained':('flags!=2','flags==2'),
        'equal':('site and equal','site or equal')}
    yield 'walk',P('walk.lsrk').read_text(),walk_tests(),{
        'm2':('CE_PROJECTION_LIMIT: u32=65536','CE_PROJECTION_LIMIT: u32=4096'),
        'reverse':('pending.push(children[i])','pending.push(children[children.len-1-i])'),
        'stage':('or held!=mounted','or held==mounted'),
        'placeholder':('if (visits[k]>>63)==0','if (visits[k]>>63)!=0')}
    yield 'structure',join(['vendor/base/007/text.lsrk','candidate.lsrk','structure.lsrk']),structure_tests(),{
        'coalesce':('parts[p-1]==a','parts[p-1]!=a'),
        'holder':('i>=index[j+1]','i>index[j+1]'),
        'depth':('spans[j-2]<=spans[j+1]','spans[j-2]<spans[j+1]'),
        'shift':('pos+=width','pos+=0')}
    yield 'order',P('order.lsrk').read_text(),order_tests(),{
        'tie':('w>best.weight','w>=best.weight'),'weight':('q.weight+%weights[i]','weights[i]')}
    yield 'publication',P('publication.lsrk').read_text(),flag_tests(),{
        'editor':('flags=flags|facts[2]','flags=flags|facts[1]')}
    yield 'intrinsics',P('intrinsics.lsrk').read_text(),P('oracle/intrinsics_test.lsrk').read_text(),{
        'retire':('if op==2:', 'if op==3:'),
        'snapshot':('shown[i]!=as_u64(value.generation)','shown[i]==as_u64(value.generation)'),
        'commit':('let op=2-as_u32(updates[9+i*2])','let op=2+as_u32(updates[9+i*2])')}
    yield 'image_sizes',P('vendor/base/007/text.lsrk').read_text()+'\n'+P('image_sizes.lsrk').read_text(),images_tests(),{
        'future':('row[1]>header[2]','row[1]>=header[2]'),
        'caption':('row[13]==0','row[13]!=0'),
        'source':('if not ce_projection_same(pool:, a: name','if ce_projection_same(pool:, a: name'),
        'finite':('bits<0x7f800000','bits<=0x7f800000')}

def generate():
    pub=(src/'publication.rs').read_text()
    a=pub.index('let spec = format!(')
    b=pub.index('                insert(sides, exact_scene::MenuCommand',a)
    original='fn original_spec(menu_placement:&str,key_shortcuts:&str,title:&str)->String{'+pub[a:b]+'spec}'
    generated=P('oracle/generated.rs').read_text()+P('oracle/candidate.rs').read_text()+P('oracle/dimensions.rs').read_text()+P('oracle/seams.rs').read_text()+P('oracle/limits.rs').read_text()+original
    private=(src/'publication/structure.rs').read_text()
    generated+='\n'+private[private.index('fn heaviest_increasing('):]+'\n'+P('oracle/gaps.rs').read_text()
    (work/'generated.rs').write_text(generated)

def overflow():
    probe=work/'weight.lsrk'
    probe.write_text(join(['order.lsrk','oracle/overflow_test.lsrk']))
    run(laser,'build',probe,'--release','--lean','--emit-abi',abi,'--static-lib',abi/'libweight.a')
    private=(src/'publication/structure.rs').read_text()
    (work/'overflow.rs').write_text(P('oracle/overflow.rs').read_text()+'\n'+private[private.index('fn heaviest_increasing('):])
    modes={}
    for checks,debug in [('no','yes'),('yes','no')]:
        run('rustc','--edition=2021','-Awarnings','-O','-C','overflow-checks='+checks,'-C','debug-assertions='+debug,
            'overflow.rs','-L','abi','-lstatic=weight','-o','overflow',cwd=work)
        modes[checks]=run('./overflow',checks,cwd=work).strip()
    return modes

def main():
    quick='quick' in sys.argv
    k_only='k' in sys.argv
    base=P('vendor/base/007/text.lsrk')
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
        from concurrent.futures import ThreadPoolExecutor
        import integrate
        from harvest import trace
        harvest()
        def oracle():
            original=integrate.reference()
            results=trace()
            assert all(not r['exit'] and r['passed'] for r in results), results
            for name in ['image','flags','splice','change','walk']:
                check_vector(name,(work/name).read_text())
            return original,results
        runner=ThreadPoolExecutor(max_workers=1)
        reference=None if "--serial" in sys.argv else runner.submit(oracle)
    build(source(),report['rungs'][1])
    if not k_only:
        generate()
        report["overflow_checks"]=overflow()
        run('rustc','--edition=2021','-Awarnings','-O','generated.rs','-L','abi','-lstatic=projection','-lstatic=ledger','-o','generated',cwd=work)
        count,structural,owner,epochs,visits,limits=map(int,run('./generated',cwd=work).split())
        assert structural>0 and owner>0 and epochs==visits==16384
        report['large_walk_and_reverse_cases']=limits
        report['epoch_cases']=epochs
        report['visit_cases']=visits
        report['owner_operations']=owner
        report['float_cases_per_entry']=count
        report['generated_reorders']=structural
        assert count>=1000000
        report['byte_ranges_per_entry']=count
    report['vectors']={name:len(rows(name)) for name in ['order','flags','image','splice','change','walk']}
    for name,impl,cases,mutations in suites():
        report['rungs'][2][name]=replay(name,impl,cases,mutations)
    if not k_only:
        report["stock_contract"],report["harvest"]=oracle() if reference is None else reference.result()
        runner.shutdown()
        P("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        report['rungs'][3]=integrate.run()
        import controls
        report['export_checks']=controls.run()
        P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        results=report['rungs'][3]['results']
        stock,adapted=report['stock_contract'],results['engine']
        assert all(not results[k]['exit'] for k in ['assigned','library','dependent'])
        assert stock['exit']==adapted['exit'] and stock.get('failures',[])==adapted.get('failures',[])
        print('Stock and adapted package failures match:',stock.get('failures',[]),flush=True)

if __name__=='__main__':
    main()
