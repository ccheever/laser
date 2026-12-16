"""Identify real libtest executables, then bypass one K entry per replay."""
import json,subprocess
from pathlib import Path

def executables(args,wd,env):
    cmd=args[:args.index('--')]+['--no-run','--message-format=json']
    result=subprocess.run(cmd,cwd=wd,env=env,text=True,stdout=subprocess.PIPE,check=True)
    for line in result.stdout.splitlines():
        msg=json.loads(line)
        if msg.get('executable') and msg['profile']['test']:
            yield Path(msg['executable']),Path(msg['manifest_path']).parent

def reject(report,wd,env,out,profile):
    candidates={}
    for package in ('entries','profile','core','sources','2d','3d'):
        row=report[package]
        observed=row['calls']
        binaries=[(profile,wd)] if package=='profile' else executables(row['command'],wd,env)
        passed={name for name,status in row['tests'] if status=='ok'}
        for binary,cwd in binaries:
            names=subprocess.check_output([binary,'--list'],text=True,cwd=cwd,env=env)
            for name in [line[:-6] for line in names.splitlines() if line.endswith(': test')]:
                if name not in passed or name not in observed:continue
                for api in observed[name]:
                    options=candidates.setdefault(api,[])
                    options.append((len(observed[name]),package,name,binary,cwd))
    required=set(Path('oracle/runtime.txt').read_text().split())
    assert required and required<=candidates.keys(),sorted(required-candidates.keys())
    # A generic decoder in tier_inputs must not mask a bypass of T::decode.
    for test,prefixes in [('fixed_rows',('pc_row_encode.','pc_row_decode.')),
                          ('math_operations',('pc_math.',)),('lane_operations',('pc_lanes.',)),
                          ('settings_operations',('pc_settings.',)),('direct_geometry',('pc_nearest','pc_sweep')),
                          ('direct_owed',('pc_owed_decode','pc_owed_encode','pc_owed_copy','pc_owed_evolved','pc_read_saved')),
                          ('retained_ids',('pc_retained',))]:
        expected={api for api in required if any(api==p or (p.endswith(".") and api.startswith(p)) for p in prefixes)}
        got=set(report['entries']['calls'].get(test,[]))
        assert expected and expected<=got,(test,sorted(expected-got))
    path=out/'fault.calls'
    faults={}
    for api in sorted(candidates):
        for _,package,name,binary,cwd in sorted(candidates[api]):
            path.write_text('')
            cmd=[str(binary),'--exact',name,'--include-ignored']
            result=subprocess.run(cmd,cwd=cwd,env=dict(env,PC_CALLS=str(path),PC_SKIP_K=api),
                                  stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if '!'+api not in path.read_text().splitlines():continue
            assert result.returncode and 'FAILED' in result.stdout,(api,cmd,result.stdout[-500:])
            faults[api]=dict(package=package,command=cmd,exit=result.returncode)
            break
        assert api in faults,api
    print(len(faults),'individual K bypasses rejected',flush=True)
    from controls import probe
    report['flipped']={}
    for api in sorted(required):
        proof=probe(api,candidates[api],env,path)
        assert proof,('no observable effect from altered K return',api)
        report['flipped'][api]=proof
    failures=sum(bool(v['exit']) for v in report['flipped'].values())
    print(len(required),'altered successful K returns observed,',failures,'test failures,',
          len(required)-failures,'changed subsequent inputs',flush=True)
    return faults

def ledger(report,root):
    """Require live K returns for every applicable case of each credited file."""
    import csv,re
    reached={k:{name.split('::')[-1].split(' - should panic')[0]
                for name in report[k]['calls']} for k in ('core','2d','3d')}
    with open('coverage.csv') as f:
        rows=list(csv.DictReader(f))
    assert len(rows)==len({r['rust_path'] for r in rows})
    for row in rows:
        path=root/row['rust_path']
        assert path.read_bytes().count(b'\n')==int(row['rust_lines']),path
        if row['kind']=='test':assert row['status']!='complete'
        if row['status']!='replayed':continue
        cases=set(re.findall(r'#\[test\](?:(?!#\[test\]).)*?fn (\w+)\(',path.read_text(),re.S))
        assert cases,path
        shared=path.parent.name=='shared' or path.name.endswith('_tests.rs')
        for package in (('2d','3d') if shared else ('core',)):
            if path.name in ('sweep_families.rs','contact_product.rs'):
                key='grid' if path.name=='sweep_families.rs' else 'products'
                grid=report[key][package]
                prefix='sweep_families::generated::'
                successful={name for name,status in grid['tests'] if status=='ok' and grid['calls'].get(name)}
                assert {prefix+case for case in cases}<=successful
                assert grid['trajectories']>0 and grid['bytes']>0
                continue
            missing=cases-reached[package]
            if path.stem=='answer_oracle' and package=='2d':
                # The two spatial-only fixtures return immediately in 2D.
                missing-={'prism_queries_meet_the_independent_reference',
                          'point_hull_queries_meet_the_independent_reference'}
            assert not missing,(path,package,missing)
