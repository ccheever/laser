# Executed in the per-run check context, after linking the stock library.
stage='rung2'
clock=(rust/'clock.rs').read_text().split('#[cfg(test)]')[1]
inputs=re.findall(r'"timeline (?:[^"\\]|\\.)*"',clock)
cases=[s for s in inputs if '{word}' not in s]
for s in inputs:
    if '{word}' in s:
        cases.extend(s.replace('{word}',w) for w in 'auto unset NONE Inherit initial revert REVERT-layer Auto2 P LongClockNameX'.split())
Path('inputs.rs').write_text('['+','.join(cases)+']')
run('python3','-B',oracle/'external.py')
for file in ['clock','vectors','roles']:
    driver(file)
    args=['1000000'] if file=='roles' else []
    data=run('./'+file,*args)
    if args:
        ev['generated_roles']=int(re.search(r'matched (\d+) generated inputs',data).group(1))
        data=re.sub(r'matched \d+ generated inputs\n','',data)
    path=file+'.txt'
    Path(path).write_text(''.join(line.rstrip()+'\n' for line in data.splitlines()))
    compare(path,oracle/path)
    ev[('document' if file=='vectors' else file)+'_vectors']=len(data.splitlines())
raw=run('./roles','boundaries','1000000')
calls,invalid,quoted=map(int,re.fullmatch(r'compared (\d+) invalid (\d+) quoted (\d+)',raw.strip()).groups())
assert invalid and quoted and calls==ev['generated_roles']
ev['boundaries']=dict(roles=calls,status=calls,clock=calls,invalid_utf8=invalid,quoted_refusals=quoted)
Path('cases.lsrk').write_text(code+''.join(tests())+''.join(edges())+(oracle/'regressions.lsrk').read_text())
parity=run(laser,'test','cases.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000','--json',name='parity.json')
stats=json.loads(parity)
assert stats['ok'] and stats['passed'] and not stats['failed']
assert [(e['path'],e['status']) for e in stats['entries']]==[('cases.lsrk','complete')]
assert set(stats['arms'])=={'native-o3','native-asan-ubsan','pilot'}
assert stats['passed']==len(re.findall(r'^pub fn test_cs_',Path('cases.lsrk').read_text(),re.M))
ev['three_arm']=stats['passed']
ev['arms']=stats['arms']
out=run('node',oracle/'wasm.js')
ev['wasm'],ev['wasm_links']=map(int,re.fullmatch(r'wasm (\d+) links (\d+)',out.strip()).groups())
assert ev['wasm_links']
assert ev['wasm']==ev['document_vectors']+ev['roles_vectors']
stage='harvest'
harvest=src.parent/'oracle/harvest.py'
run('python3','-B',harvest,'setup')
def count(log):
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed',log)
    assert counts and sum(map(int,counts))
    return sum(map(int,counts))
ev['stock_tests']=count(cargo('test','-p','contract-syntax',cwd=work/'work',extra={'CS_CAPTURE':str(work/'harvest.bin'),'RUST_TEST_THREADS':'2','CARGO_ENCODED_RUSTFLAGS':'-L\x1fdependency='+str(work)},name='harvest.log'))
ev['harvest']=run('python3','-B',harvest,'collect').strip()
def corpus(exe,dst):
    ev['commands'].setdefault(stage,[]).append('./'+exe+' corpus')
    print(exe,'corpus',flush=True)
    with open(dst,'wb') as out:
        p=sp.run(['./'+exe,'corpus'],stdout=out,stderr=sp.PIPE)
        print(p.stderr.decode()[-1500:],flush=True)
        p.check_returncode()
    return dict(zip(('inputs','files'),map(int,re.search(rb'inputs (\d+) trees (\d+)',p.stderr).groups())))
ev['corpus']=corpus('probe','rust.bin')
