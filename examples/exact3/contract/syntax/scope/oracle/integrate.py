stage='rung3'
assert corpus('adapted','k.bin')==ev['corpus']
compare('rust.bin','k.bin')
ev['corpus']['sha256']=sha('rust.bin')
def generated(exe,dst):
    cmd=['./'+exe,'generated',str(ev['generated_roles'])]
    ev['commands'][stage].append(' '.join(cmd))
    print(*cmd,flush=True)
    with open(dst,'wb') as out:
        r=sp.run(cmd,stdout=out,stderr=sp.PIPE)
    if r.returncode:
        print(r.stderr[-2000:])
        r.check_returncode()
    return int(re.fullmatch(rb'generated (\d+)',r.stderr.strip()).group(1))
ev['generated_files']=generated('probe','generated.rust')
assert generated('adapted','generated.k')==ev['generated_files']==ev['generated_roles']
compare('generated.rust','generated.k')
ev['generated_sha256']=sha('generated.rust')
ev['bypass']=[]
for fn in sorted(names):
    ev['commands'][stage].append(f'CS_SKIP={fn} ./adapted')
    r=sp.run(['./adapted'],env={**env,'CS_SKIP':fn},stdout=sp.PIPE,stderr=sp.PIPE,timeout=60)
    assert ('bypassed '+fn).encode() in r.stderr,(fn,r.stderr[-500:])
    assert r.returncode or r.stdout!=Path('ref.txt').read_bytes(),fn
    ev['bypass'].append(fn)
stage='mutations'
log=run('python3','-B',oracle/'faults.py',name='mutate.log')
sweep=json.loads(log.strip().splitlines()[-1])
ev['mutations']=sweep.pop('counts')
ev['mutation_results']=sweep
assert set(ev['mutations'])==set((src/'sources.txt').read_text().splitlines())
assert set(ev['mutations'].values())=={40}
ev['mutation_compiler']=ev['compiler']
ev['mutation_total']=sum(ev['mutations'].values())
stage='rung3'
# Cargo sees a clean FFI wrapper, with no negative control branches.
binding(False)
flags='-L\x1fdependency='+str(work)+'\x1f--extern\x1fscope_ffi='+str(work/'libscope_ffi.rlib')
for package in ['contract-syntax','contract-types']:
    results=cargo('test','-p',package,cwd=work/'work',extra={'CARGO_ENCODED_RUSTFLAGS':flags,'CARGO_ENCODED_RUSTDOCFLAGS':flags,'RUST_TEST_THREADS':'2'},name=package+'.log')
    ev[package]=count(results)
    print(package,ev[package],flush=True)
assert ev['stock_tests']==ev['contract-syntax']
