"""Check the same shared files through real sibling imports and through the flat consumer."""
import json
from pathlib import Path

def imports(work,run,laser,arms,execute):
    probes={}
    for test in sorted(Path('shared').glob('*_tests.lsrk')):
        wasm=work/(test.stem+'.wasm')
        proof=json.loads(run(laser,'build',test,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
        assert proof['ok'] and proof['verification_mode']=='lean4'
        item=probes[test.stem]=dict(approved=proof['checks_elided'],residual=proof['checks_emitted'])
        if execute:
            native=json.loads(run(laser,'test',test,'--json'))
            tests=json.loads(run('node','oracle/wasm.mjs',wasm))
            assert native['ok'] and native['arms']==arms and native['passed']==len(tests)>0
            item.update(passed=native['passed'],arms=arms,wasm=tests)
    assert probes
    for test in sorted(Path('shared').glob('*_contracts.lsrk')):
        wasm=work/(test.stem+'.wasm')
        proof=json.loads(run(laser,'build',test,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
        assert proof['ok'] and proof['verification_mode']=='lean4'
        item=probes[test.stem]=dict(approved=proof['checks_elided'],residual=proof['checks_emitted'])
        if execute:
            raw=json.loads(run(laser,'test',test,'--json',rejected=True))
            names=contract_errors(raw,arms)
            wasm_names=json.loads(run('node','shared/oracle/contracts.mjs',wasm))
            assert sorted('laser_'+n for n in names)==sorted(wasm_names)
            item.update(rejected=names,arms=arms,wasm=wasm_names)
    return probes


def waiting():
    """Recompute waiting sizes from the group ledgers without counting a file twice."""
    import csv
    from ledger import rows
    with open('coverage.csv') as aggregate:
        assert list(csv.DictReader(aggregate))==rows(), 'refresh coverage with python3 -B oracle/ledger.py'
    sizes={}
    with open("GROUPS.tsv") as stream:
        for group in csv.DictReader(stream,delimiter="\t"):
            owner=Path(group['group'])
            with (owner/'coverage.csv').open() as table:
                for row in csv.DictReader(table):
                    if row['status']=='partial':
                        path=row['rust_path']
                        assert path not in sizes,path
                        sizes[path]=int(row['rust_lines'])
    local=set(sizes)
    requested={}
    with open('shared/consumers.tsv') as stream:
        for row in csv.DictReader(stream,delimiter='\t'):
            path=row['rust_path']
            key=row['seam'],path
            assert path.startswith('contract/') and path not in local and key not in requested
            requested[key]=row['kind']
            assert sizes.setdefault(path,int(row['rust_lines']))==int(row['rust_lines'])
    pending=set()
    names=set()
    callbacks=set()
    states={}
    last=sum(sizes.values())
    with open('SEAMS.tsv') as stream:
        for item in csv.DictReader(stream,delimiter='\t'):
            name=item['seam']
            assert name and name not in names,name
            names.add(name)
            assert item['kind'] in ('storage','payload','map','object','callback')
            state=item['state']
            assert state in ('open','published','adopted')
            paths=item['rows waiting'].split(',') if item['rows waiting'] else []
            assert len(set(paths))==len(paths) and (paths or state=='adopted'),name
            for p in paths:
                if p not in local:
                    assert requested.pop((name,p))==item['kind']
            total=sum(sizes[p] for p in paths)
            assert total==int(item['lines waiting']) and total<=last,name
            last=total
            pending.update(paths)
            if item['kind']=='callback' and state!='open':
                callbacks.add(name)
            states[state]=states.get(state,0)+1
    assert pending==set(sizes),set(sizes)-pending
    assert not requested
    # Catch missing mappings and renamed/private operations before a consumer
    # tries to import an advertised selector.
    import re
    mapped=set()
    with open('shared/callbacks.tsv') as stream:
        for name,module,entry in csv.reader(stream,delimiter='\t'):
            assert name not in mapped,name
            source=Path('shared/linked',module+'.lsrk').read_text()
            assert re.search(r'^pub fn '+re.escape(entry)+r'\(',source,re.M),(name,module,entry)
            mapped.add(name)
    assert callbacks==mapped,sorted(callbacks^mapped)
    return dict(callbacks=len(mapped),states=states,partial=len(local),lines=sum(sizes[p] for p in local),
                consumer_files=len(sizes)-len(local),consumer_lines=sum(sizes[p] for p in sizes.keys()-local))


def contract_errors(raw,arms):
    # A false result, build failure, bounds trap or timeout is not a contract violation.
    names=[]
    assert raw['arms']==arms and not raw['ok'] and raw['passed']==raw['fuel_exhausted']==0
    for failure in raw['failures']:
        name=failure['test']
        assert name.startswith('test_ks_invalid_') and name not in names
        assert 'ContractViolation' in failure['pilot'] and 'precondition failed' in failure['pilot']
        for arm in ['native-o3','native-asan-ubsan']:
            assert failure[arm]==name+' 4 0',failure
        names.append(name)
    assert len(names)==raw['failed']>0
    return names


def linked(work,run,laser,arms,body):
    """Use only published names through a genuine K module boundary."""
    import csv,runpy,shutil
    with open('shared/oracle/linked_mutations.tsv') as stream:
        faults={name:(case,a,b) for name,case,a,b in csv.reader(stream,delimiter='\t')}
    linker=runpy.run_path('shared/vendor.py')
    out={}
    import sweep_inputs
    checksum=Path('vendor/base/snapshot/007/checksum.lsrk').read_text()
    fnv=checksum.split('@export_abi\n',1)[1].split('\n\n',1)[0]
    assert fnv.startswith('pub fn base_fnv64(')
    assert Path('shared/linked/byte_keys.lsrk').read_text().startswith(fnv+'\n\n')
    enums=Path('vendor/kernel/schema/enums.lsrk').read_text()
    physical='fn sc_physical('+enums.split('fn sc_physical(',1)[1].split('\n\n',1)[0]
    assert physical+'\n\n' in Path('shared/linked/font_rows.lsrk').read_text()
    swept={'paint','projection','calculation','grid_wire','insets','validation','role_sheet','wide_values','gradient_ramp','scale','variables','wire_mask','animation','byte_keys','borders','grammar_ops','box_controls','effect_link','font_rows','build_files','geometry','arc_ranges','family','dispatch','equivalence','hold_rows','block_pool','font_math','field_ids','entry_parsers'}
    swept.update(p.stem for p in Path('shared/oracle/sweeps').glob('*.json'))
    grammar=runpy.run_path('shared/oracle/calculation.py')['cases']()
    assert Path('shared/oracle/calculation_tests.lsrk').read_text().endswith(grammar)
    for key,reader,count in [('grid_wire','ks_gw_check',64),('role_sheet','ks_rs_render',48),
                             ('gradient_ramp','ks_rc_render',30),('variables','ks_tv_css',35),
                             ('animation','ks_tc_parse',30),('byte_keys','ks_bk_sequence',12),
                             ('borders','ks_br_stock',24),('box_controls','ks_cs_stock',18),
                             ('effect_link','ks_el_stock',24),('font_rows','ks_fr_case',36),
                             ('geometry','ks_geo_stock',17),
                             ('arc_ranges','ks_ar_stock',40),
                             ('family','ks_fa_stock',24),
                             ('dispatch','ks_ds_stock',32),
                             ('equivalence','ks_eq_stock',80),
                             ('hold_rows','ks_hr_stock',12),
                             ('block_pool','ks_bp_stock',8),
                             ('font_math','ks_fm_stock',40),
                             ('field_ids','ks_fi_stock',26),
                             ('entry_parsers','ks_ep_stock',48)]:
        client=Path(f'shared/oracle/{key}_tests.lsrk').read_text()
        expected=Path(f'shared/oracle/{key}.txt').read_text().splitlines()
        assert len(expected)==count
        for i,raw in enumerate(expected):
            data=bytes.fromhex(raw)
            if key in ('grid_wire','gradient_ramp'):
                assert data[0]==i
                if key=='gradient_ramp':
                    assert (len(data)-1)%8==0
                    if i>=12: assert len(data)==225
            elif key=='geometry':
                assert data[0]==i and len(data)==2+data[1]+(4 if i<8 else 20 if i<12 else 24)
            elif key=='arc_ranges':
                assert data[:2]==bytes(divmod(i,4)) and len(data)==20+data[3] and data[2]<0x67
            elif key=='family':
                assert data[0]==i and data[1]<=6 and len(data)==4+data[2]+(0 if data[3]==255 else data[3])
            elif key=='dispatch':
                assert data[0]==i//8 and len(data)>=5+data[1] and data[-1]==10
            elif key=='equivalence':
                assert data[:2]==bytes(divmod(i,20)) and data[3] in (0,1)
                j=4
                for _ in range(2):
                    assert data[j]<=36 and 0<data[j+1]<=32
                    end=j+2+9*data[j+1]
                    assert end<=len(data) and all(data[k]<=3 for k in range(j+2,end,9))
                    j=end
                assert j==len(data)
            elif key=='hold_rows':
                assert data[0]==i and len(data)==1+20*48
                for j in range(1,len(data),20):
                    assert all(x<limit for x,limit in zip(data[j:j+4],(4,6,6,5)))
                    assert all(0<x<=27 for x in data[j+4:j+8])
                    assert all(x<=6 for x in data[j+8:j+20:2])
                    assert all(x<4 or x==255 for x in data[j+9:j+20:2])
            elif key=='block_pool':
                assert data[0]==i and len(data)==1+40*12
                for j in range(1,len(data),12):
                    assert all(x<limit for x,limit in zip(data[j:j+4],(3,5,5,4)))
                    assert all(0<x<=16 for x in data[j+4:j+7])
                    assert all(x<=5 for x in data[j+7:j+12])
            elif key=='font_math':
                assert data[0]==i and data[89]<=8 and len(data)==90+7*data[89]
                for start,end in ((33,61),(61,89),(90,len(data))):
                    keys=data[start:end:7]
                    assert list(keys)==sorted(set(keys))
                    assert all(x<=7 for x in data[start+1:end:7])
            elif key=='field_ids':
                assert data[0]==i
                if i<16:
                    assert len(data)==129
                    assert all(int.from_bytes(data[5+8*j:9+8*j],'little')==16*i+j for j in range(16))
                else:
                    n=int.from_bytes(data[33:37],'little')
                    assert n<=256 and len(data)==181+n
                    assert list(data[37:37+n])==sorted(set(data[37:37+n]))
                    groups=[int.from_bytes(data[p:p+32],'little') for p in range(37+n,len(data),36)]
                    assert sum(bin(x).count('1') for x in groups)==n
                    assert sum(groups)==int.from_bytes(data[1:33],'little')
            elif key=='entry_parsers':
                assert data[:2]==bytes(divmod(i,6)) and data[2] in (0,1) and len(data)>7
            elif key=='font_rows':
                assert len(data)==144 and data[0]==i
                assert data[1]<=1 and data[2]<4 and data[3]<=1
                for offset,count in [(16,12),(48,23)]:
                    assert sum(bin(b).count('1') for b in data[offset:offset+32])==count
            elif key=='box_controls':
                assert len(data)==102 and data[:2]==bytes(divmod(i,3))
            elif key=='effect_link':
                assert len(data)>=3 and data[0]==i//12 and data[1] in (0,1,2,3,255)
            elif key=='borders':
                assert data[0]==i and 0<data[1]<len(data)-2
                if i%2:
                    last=bytes.fromhex(expected[i-1])
                    assert data[1:2+data[1]]==last[1:2+last[1]]
            elif key=='byte_keys':
                assert data[0]==i and len(data)==241
                for j in range(48):
                    op,arg,serial,value,refs=data[1+5*j:6+5*j]
                    assert op in (0,1,2) and arg<(6,12,j)[op]
                    assert serial<=48 and value<=48 and refs<=48
                    assert (serial!=0)==(value!=0)==(refs!=0)
            elif key=='animation':
                assert data[0]==i//5 and data[1] in (0,1) and data[2]<=len(data)-3
                assert (len(data)>3+data[2])==bool(data[1])
            elif key=='variables':
                assert data[0]==i//7 and int.from_bytes(data[1:3],'little')<=len(data)-3
            elif i==0:
                assert data==b'\0'
            elif i<=44:
                assert data[:2]==bytes([1,i-1])
            else:
                assert 1<data[0]<=6
            arg=''.join('\\x%02x'%b for b in data)
            assert client.count(f'{reader}(b"{arg}")')==1,(key,i)
    for path in linker['files']():
        key=path.stem
        folder=work/('consumer_'+key)
        folder.mkdir(exist_ok=True)
        (folder/'api.lsrk').write_text(linker['module'](body,[key]))
        test=folder/'client.lsrk'
        test.write_text(runpy.run_path("shared/oracle/clients.py")["tests"](key))
        wasm=folder/'client.wasm'
        raw=json.loads(run(laser,'test',test,'--json'))
        assert raw['ok'] and raw['arms']==arms and raw['passed']>0
        proof=json.loads(run(laser,'build',test,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
        assert proof['ok'] and proof['verification_mode']=='lean4'
        cases=json.loads(run('node','oracle/wasm.mjs',wasm))
        assert len(cases)==raw['passed']
        module=folder/'api.lsrk'
        original=module.read_text()
        if key in swept:
            plan=sweep_inputs.verify(key,original,test.read_text())
            swept.remove(key)
        else:
            plan=None
        case,a,b=faults.pop(key)
        assert original.count(a)==1 and a!=b,(key,case)
        try:
            module.write_text(original.replace(a,b))
            result=json.loads(run(laser,'test',test,'--json',rejected=True))
            assert result['arms']==arms and result['failed']>0 and not result['ok'],case
            assert result['fuel_exhausted']==0 and result['passed']+result['failed']==raw['passed']
        finally:
            module.write_text(original)
        out[key]=dict(arms=arms,passed=raw['passed'],wasm=cases,refused=[case],
                      approved=proof['checks_elided'],residual=proof['checks_emitted'])
        if plan:
            out[key]['fast_sweep']=plan
    assert not faults and not swept
    return out


def generated(cargo,stock,stage,env):
    """Compare each published operation with public stock methods."""
    import shutil
    for key in ("paint","grid_wire","role_sheet","gradient_ramp","variables","animation","byte_keys","borders","box_controls","effect_link","font_rows","geometry","arc_ranges","family","dispatch","equivalence","hold_rows","block_pool","font_math","field_ids","entry_parsers"):
        example=stock/"kernel/style/examples"/(key+"_stock.rs")
        shutil.copy(Path("shared/oracle")/(key+".rs"),example)
        try:
            raw=cargo("stock","run","-p","exact-kernel-style","--example",example.stem)
        finally:
            example.unlink(missing_ok=True)
        assert raw==(Path("shared/oracle")/(key+".txt")).read_text()
        stage[key+"_records"]=len(raw.splitlines())
    jobs = [
        ('client', 'linked', '517a30e5', ['columns', 'box', 'text', 'property']),
        ('retained', 'retained', '5e1ec7ed', ['nonempty', 'equal', 'changed', 'text_pixels']),
        ('scope', 'scoped', '1e7a53c1', ['theme_color', 'role_named', 'font_from_ancestor']),
    ]
    for source, key, seed, names in jobs:
        example = stock / 'kernel/style/examples' / (key + '_style.rs')
        shutil.copy(Path('shared/oracle') / (source + '.rs'), example)
        try:
            data = cargo('stock', 'run', '-p', 'exact-kernel-style', '--example', example.stem, env=env)
        finally:
            example.unlink(missing_ok=True)
        count, counts = data.split(' ', 1)
        n = int(count)
        accepted = json.loads(counts)
        assert n >= 1000000 and len(accepted) == len(names) and all(0 < x < n for x in accepted)
        stage[key + '_generated'] = dict(per_entry=n, seed=seed, accepted=dict(zip(names, accepted)))
        print(key, 'style', n, accepted, flush=True)
