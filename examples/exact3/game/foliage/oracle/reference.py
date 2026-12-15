# Compile both the engine's macro and its caller under the same native cfg.
def baked(arm):
    test=crate/'tests/port_baked.rs'
    shutil.copyfile(oracle/'baked.rs',test)
    saved=env.get('CARGO_ENCODED_RUSTFLAGS')
    flags=saved.split('\x1f') if saved else env.get('RUSTFLAGS','').split()
    env['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join(flags+['--cfg','exact_baked_shaders'])
    try:
        cargo('test','--test','port_baked')
        cases=evidence['commands'][-1]['cases']
        assert 'baked_registration' in cases
        evidence.setdefault('baked_registration',{})[arm]=cases
    finally:
        test.unlink()
        if saved is None: del env['CARGO_ENCODED_RUSTFLAGS']
        else: env['CARGO_ENCODED_RUSTFLAGS']=saved

baked('rust')
