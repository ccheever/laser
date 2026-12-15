import os,re,json

def integrate(run,root,work):
    # Isolate private row and storage cases so its writer failure branches can be
    # exercised without normalizing the input through PRJ1 first.
    laser=os.environ['LASER']
    (work/'edge.lsrk').write_text((work/'host.lsrk').read_text()+'\n'+(root/'oracle/edges.lsrk').read_text())
    row,log=run(2,laser,'test','edge.lsrk','--pilot-fuel','200000000','--json')
    row['results']=json.loads(log)
    name='laser_test_sh_private_boundaries'
    row,log=run('wasm',laser,'build','edge.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=8388608','--wasm-export',name)
    n,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    row.update(approved=n,residual=total-n)
    row,log=run('wasm','env','SH_WASM=edge.wasm','node',root/'oracle/wasm.mjs',name)
    row['passed']=log.count('passed')
    assert row['passed']==1
    run(3,'python3','oracle/adapter/wire.py',cwd=root)
    run(3,'python3','oracle/adapter/install.py',cwd=root)
    cargo=['cargo','test','--offline','--locked','--profile','host-dev','-p']
    for package in ['exact-sdui-host','exact-sdui-server']:
        path=work/(package+'.calls')
        path.write_text('')
        os.environ['SH_TRACE']=str(path)
        row,log=run(3,*cargo,package,cwd=work/'reference')
        row['cases']=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        row['passed']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
        assert row['passed']==len(row['cases'])>0
        calls={}
        for line in path.read_text().splitlines():
            name,symbol=line.split('\t')
            calls.setdefault(name,set()).add(symbol)
        row['calls']={k:sorted(v) for k,v in sorted(calls.items())}
        seen=set().union(*calls.values())
        assert seen
        if package=='exact-sdui-host':
            assert {'sh_host','sh_node','sh_frame','sh_commit','sh_edit','sh_mount','sh_index','sh_json','sh_prj_encode','sh_prj_decode','sh_ledger_step'}<=seen,seen
        del os.environ['SH_TRACE']
    name='widget_and_remote_regions_project_real_core_session_nodes_with_properties_and_roles'
    row,log=run(3,'env','SH_REFUSE=sh_node',*cargo,'exact-sdui-host','--test','scene_projection',name,'--','--exact',cwd=work/'reference',fail=True)
    assert 'negative control refused sh_node' in log and '1 failed' in log
    row['refused']=name
