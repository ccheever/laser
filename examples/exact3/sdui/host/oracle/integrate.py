from results import checked
import os,re
from artifacts import artifacts,executable

def integrate(run,root,work,wasm=True):
    # Isolate private row and storage cases so its writer failure branches can be
    # exercised without normalizing the input through PRJ1 first.
    laser=os.environ['LASER']
    (work/'edge.lsrk').write_text((work/'host.lsrk').read_text()+'\n'+(root/'oracle/stream.lsrk').read_text()+'\n'+(root/'oracle/edges.lsrk').read_text())
    row,log=run(2,laser,'test','edge.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000','--json')
    checked(row,log,work/'edge.lsrk')
    if wasm:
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
    skipped,observed=set(),set()
    for package in ['exact-sdui-host','exact-sdui-server']:
        # Same original cases on the stock workspace. A correct answer
        # alone cannot establish that a particular binding was necessary.
        stock_trace=work/(package+'.stock.calls')
        stock_trace.write_text('')
        original,baseline=run('stock','env','SH_TRACE='+str(stock_trace),'cargo','test','--offline','--locked','--release',
                              '--lib','--tests','-p',package,'--message-format=json',cwd=work/'stock')
        original['cases']=sorted(re.findall(r'^test (\S+) \.\.\. ok$',baseline,re.M))
        original['passed']=len(original['cases'])
        path=work/(package+'.calls')
        path.write_text('')
        os.environ['SH_TRACE']=str(path)
        row,log=run(3,*cargo,package,'--message-format=json',cwd=work/'reference')
        row['cases']=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        row['passed']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
        assert row['passed']==len(row['cases'])>0
        assert sorted(row['cases'])==original['cases'],(package,row['cases'],original['cases'])
        calls={}
        for line in path.read_text().splitlines():
            name,symbol=line.split('\t')
            calls.setdefault(name,set()).add(symbol)
        row['calls']={k:sorted(v) for k,v in sorted(calls.items())}
        seen=set().union(*calls.values())
        stock_calls={x.split('\t')[1] for x in stock_trace.read_text().splitlines()}
        original['calls']=sorted(stock_calls)
        original['missing']=sorted(seen-stock_calls)
        assert not stock_calls and set(original['missing'])==seen
        assert seen
        if package=='exact-sdui-host':
            assert {'sh_host','sh_node','sh_receive','sh_apply','sh_connect','sh_commit','sh_edit','sh_checkpoint','sh_mount','sh_index','sh_publish','sh_export','sh_prj_encode','sh_prj_decode','sh_ledger_step'}<=seen,seen
        del os.environ['SH_TRACE']
        controls(run,log,package,calls,skipped,work)
        observed.update(seen)
    assert skipped==observed,observed-skipped
    extra(run,root,work,skipped)

def binaries(log,package):
    for row in artifacts(log):
        if not row['profile']['test']: continue
        if package+'@' in row['package_id'] and row.get('executable'):
            yield row['executable']

def controls(run,log,package,calls,seen,work):
    # Use Cargo's emitted executable paths, even on toolchains without
    # a deps directory. Try each entry on a test that actually reached it.
    tests={}
    for exe in binaries(log,package):
        _,listing=run('skip',exe,'--list',cwd=work/'reference/sdui'/package.split('-')[-1])
        for case in re.findall(r'^(.+): test$',listing,re.M):
            tests[case]=exe
    assert tests,package
    candidates={}
    for name,syms in calls.items():
        if name in tests:
            for symbol in syms:
                candidates.setdefault(symbol,[]).append(name)
    for symbol in sorted(set(candidates)-seen):
        # Prefer the shortest trace, so that a skipped call is not
        # hidden by an earlier expected refusal.
        for case in sorted(candidates[symbol],key=lambda x:(len(calls[x]),x)):
            row,err=run('skip','env','SH_SKIP='+symbol,tests[case],case,'--exact','--nocapture',
                        cwd=work/'reference/sdui'/package.split('-')[-1],observe=True)
            row.update(symbol=symbol,case=case)
            if row['exit'] and 'skipped before K '+symbol in err and '1 failed' in err:
                after,err=run('after','env','SH_AFTER='+symbol,tests[case],case,'--exact','--nocapture',
                              cwd=work/'reference/sdui'/package.split('-')[-1],observe=True)
                after.update(symbol=symbol,case=case)
                if not (after['exit'] and 'discarded after K '+symbol in err and '1 failed' in err):
                    continue
                seen.add(symbol)
                break
        else:
            raise AssertionError((symbol,candidates[symbol],err[-600:]))

def extra(run,root,work,skipped):
    import shutil,hashlib
    # The reference example must match stock output and cover its K routes.
    # The same gate must reject the unmodified executable even with identical bytes.
    required={'sh_select','sh_role','sh_prj_encode','sh_json','sh_lower_chart',
              'sh_reply','sh_math','sh_diagram','sh_sdv_encode','sh_hits','sh_base64'}
    log=[]
    stock=None
    for name,flags in [('stock',['--release']),('reference',['--profile','host-dev'])]:
        dst=work/name
        shutil.copyfile(root/'oracle/routes.rs',dst/'sdui/host/examples/sh_routes.rs')
        if name=='reference':
            with (dst/'sdui/host/examples/sh_routes.rs').open('a') as f:
                f.write('\n#[allow(dead_code)] #[path="../src/k.rs"] mod k;\n')
        row,msg=run('routes','cargo','build','--offline','--locked',*flags,'--message-format=json',
                    '-p','exact-sdui-host','--example','sh_routes',cwd=dst)
        exe=executable(msg,'sh_routes')
        path=work/'routes.calls'
        path.write_text('')
        row,text=run('routes','env','SH_TRACE='+str(path),exe)
        calls={x.split('\t')[1] for x in path.read_text().splitlines()}
        row['calls']=sorted(calls)
        row['missing']=sorted(required-calls)
        if name=='stock':
            assert not calls and row['missing']
            stock=row
        else:
            assert not row['missing'],row
            stock['missing']=sorted(calls-set(stock['calls']))
            assert set(stock['missing'])==calls
        log.append(text)
        row['sha256']=hashlib.sha256(text.encode()).hexdigest()
    assert log[0]==log[1],log
    for symbol in sorted(calls-skipped):
        row,text=run('skip','env','SH_SKIP='+symbol,exe,fail=True)
        assert 'skipped before K '+symbol in text
        row.update(symbol=symbol,case='sh_routes')
        row,text=run('after','env','SH_AFTER='+symbol,exe,fail=True)
        assert 'discarded after K '+symbol in text
        row.update(symbol=symbol,case='sh_routes')
        skipped.add(symbol)
    # Three exported helpers are reached from K only. Every direct adapter
    # entry must have been observed and independently refused.
    declared=set(re.findall(r'^pub fn (sh_\w+)\(',(work/'abi/host.rs').read_text(),re.M))
    assert skipped==declared-{'sh_delta_gate','sh_lower_bound','sh_stage_slots'},(declared-skipped,skipped-declared)
