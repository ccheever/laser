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

# The renderer's view of the producer, compared across arms (oracle/frames.rs).
def frames(arm=None):
    test=crate/'tests/port_frames.rs'
    shutil.copyfile(oracle/'frames.rs',test)
    out=work/f'frames-{arm or "poisoned"}.txt'
    if out.exists(): out.unlink()
    env['PORT_FRAMES']=str(out)
    try:
        if arm is None:
            failed=_try('--test','port_frames')
            if failed: return failed
            return [] if out.read_text()==transcripts['rust'] else ['port_frames transcript differs from unmodified Rust']
        cargo('test','--test','port_frames')
        assert evidence['commands'][-1]['cases']==['port_frames']
        text=out.read_text()
        assert transcripts.setdefault(arm,text)==text, 'frame transcript is not deterministic'
        evidence.setdefault('frames',{})[arm]=dict(lines=text.count('\n'),sha256=hashlib.sha256(text.encode()).hexdigest())
        return []
    finally:
        test.unlink()
        del env['PORT_FRAMES']

transcripts={}
frames('rust')
frames('rust')
baked('rust')
