# Also exercise both opt-in school measurements and the native example entry.
for key,args in [('school_measurements',['test','--test','steer','--','--ignored','--test-threads=1']),('native_digest',['run','--example','steer_digest'])]:
    cmd=['cargo',args[0],'--offline','--locked','-p','exact-game-steer',*args[1:]]
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    (s/(key+'.log')).write_text(result.stdout+result.stderr)
    assert result.returncode==0,result.stderr[-1000:]
    if key=='native_digest': assert result.stdout.strip()=='0x266073a91a09ee08',result.stdout
    else: assert totals(result.stdout)['passed']==stats['exact-game-'+name]['ignored']
    stats[key]=dict(command=' '.join(cmd),passed=1 if key=='native_digest' else totals(result.stdout)['passed'],ignored=0)
# Cross-compile the same verified C11 ABI for the Rust wasm32 host. The
# separate laser wasm32 build has already run the entire vector suite.
target='wasm32-unknown-unknown'
cross=s/'cross'
cross.mkdir(exist_ok=True)
invoke('clang','-target',target,'-O3','-ffreestanding','-DLASER_FREESTANDING','-std=c11','-ffp-contract=off','-c',s/'abi/port.c','-o',cross/'port.o')
invoke('llvm-ar','rcs',cross/'libport.a',cross/'port.o')
invoke('rustc','--target',target,'--edition=2021','--crate-name','port_ffi','--crate-type','rlib','-O',s/'abi/port.rs','-L',f'native={cross}','-l','static=port','-o',cross/'libport_ffi.rlib')
wasm=env.copy()
wasm.pop('RUSTFLAGS')
wasm.pop('RUSTDOCFLAGS')
wasm['CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS']=f'-Ldependency={cross} --extern port_ffi={cross}/libport_ffi.rlib'
cmd=['cargo','build','--offline','--locked','--release','--target',target,'-p','exact-game-steer','--example','steer_digest_wasm']
result=subprocess.run(cmd,cwd=game,env=wasm,capture_output=True,text=True)
(s/'game-wasm.log').write_text(result.stdout+result.stderr)
assert result.returncode==0,result.stderr[-1800:]
module=s/'target'/target/'release/examples/steer_digest_wasm.wasm'
digest=subprocess.check_output(['node','oracle/digest.mjs',module],text=True).strip()
assert digest=='0x266073a91a09ee08',digest
stats['wasm_digest']=dict(command=' '.join(cmd)+' && node oracle/digest.mjs',passed=1,digest=digest)
