stage='rung3'
assert corpus('adapted','k.bin')==ev['corpus']
compare('rust.bin','k.bin')
ev['corpus']['sha256']=sha('rust.bin')
ev['bypass']=[]
for fn in sorted(names):
    ev['commands'][stage].append(f'CS_SKIP={fn} ./adapted')
    r=sp.run(['./adapted'],env={**env,'CS_SKIP':fn},stdout=sp.PIPE,stderr=sp.PIPE,timeout=60)
    assert ('bypassed '+fn).encode() in r.stderr,(fn,r.stderr[-500:])
    assert r.returncode or r.stdout!=Path('ref.txt').read_bytes(),fn
    ev['bypass'].append(fn)
# Cargo sees a clean FFI wrapper, with no negative control branches.
binding(False)
flags='-L\x1fdependency='+str(work)+'\x1f--extern\x1fscope_ffi='+str(work/'libscope_ffi.rlib')
for package in ['contract-syntax','contract-types']:
    results=cargo('test','-p',package,cwd=work/'work',extra={'CARGO_ENCODED_RUSTFLAGS':flags,'CARGO_ENCODED_RUSTDOCFLAGS':flags,'RUST_TEST_THREADS':'2'},name=package+'.log')
    ev[package]=count(results)
    print(package,ev[package],flush=True)
assert ev['stock_tests']==ev['contract-syntax']
stage='mutations'
log=run('bash',oracle/'mutate.sh',extra={'SC_SAMPLE':'2','SC_JOBS':'2'},name='mutate.log')
ev['mutations']={}
for name,seeded,refused,timeouts,survived in re.findall(r'kmutate: (\w+.lsrk): (\d+) seeded, (\d+) refused, (\d+) timed out, (\d+) SURVIVED',log):
    assert seeded==refused and timeouts==survived=='0'
    ev['mutations'][name]=int(refused)
assert set(ev['mutations'])==set((src/'sources.txt').read_text().splitlines())
