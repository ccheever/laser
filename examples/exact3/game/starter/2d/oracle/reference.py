# game/dev uses the real binary via Cargo, outside the Cargo dependency graph.
def native_reload():
    tools=work/'offline'
    tools.mkdir(exist_ok=True)
    # The unmodified Bun test owns the build command. Require the same
    # offline and lock constraints for its Cargo subprocess as for ours.
    wrapper=tools/'cargo'
    wrapper.write_text(f"""#!{sys.executable}
import os, sys
cargo={shutil.which('cargo')!r}
assert sys.argv[1]=='build'
os.execv(cargo,[cargo,'build','--offline','--locked',*sys.argv[2:]])
""")
    wrapper.chmod(0o755)
    original=env['PATH']
    env['PATH']=str(tools)+os.pathsep+original
    # Bun omits passing test names when it detects an agent harness, and
    # the name is how this driver proves the filter selected the real case.
    quiet={k:env.pop(k) for k in ('CLAUDECODE','AGENT','REPL_ID') if k in env}
    try:
        output=run('bun','test','./dev/tests/loop.test.mjs','-t','real compiled Rust game',cwd=game)
    finally:
        env['PATH']=original
        env.update(quiet)
    if not re.search(r'\b1 pass\b',output) or 'exact-game-starter-2d' not in output:
        raise RuntimeError(output[-2000:])
    evidence['commands'][-1].update(passed=1,failed=0,case='real compiled Rust game (live O14 reload, witness, restart, and back)')
    return 1

# Compare the actual programs, including the drive's two restart modes.
def programs():
    drive=work/'drive.bin'
    def example(*cmd):
        return cargo('run','--quiet',*cmd).strip()
    example('--example','drive','--','write',drive)
    histories=[example('--example','drive','--',mode,drive) for mode in ('run','loaded','restarted')]
    assert len(set(histories))==1 and len(histories[0].splitlines())==2
    schema=example('--example','schema')
    held=example('--bin',package,'--','--held','--ticks','60','--hash')
    # Every bound key, through the binary's own bindings.
    script=work/'keys.script'
    script.write_text('0 key ArrowRight down\n4 key ArrowRight up\n5 key KeyA down\n8 key KeyA up\n'
                      '9 key KeyD down\n11 key KeyD up\n12 key ArrowLeft down\n13 key ArrowLeft up\n')
    keys=example('--bin',package,'--','--held','--ticks','20','--input',script,'--hash')
    # The window's view as numbers, and the frames with the producers' atlas.
    report,frames=work/'report.json',work/'frames.bin'
    for path in (report,frames):
        if path.exists(): path.unlink()
    example('--bin',package,'--','--held','--ticks','2','--report',report,'--frames',frames)
    digest=lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    return dict(native_reload=native_reload(), pins=histories[0].splitlines(), held=held, keys=keys,
                schema_sha256=hashlib.sha256(schema.encode()).hexdigest(),
                drive_sha256=hashlib.sha256(drive.read_bytes()).hexdigest(),
                report_sha256=digest(report), frames_sha256=digest(frames))

expected=programs()

def saved_profiles(arm):
    shutil.copyfile(oracle/'profiles.rs',crate/'tests/port_profiles.rs')
    names={}
    flag='profile.release.package.'+package+'.overflow-checks=false'
    for variant,profile in [('debug',[]),('release',['--release']),('wrap',['--release','--config',flag])]:
        env['PORT_OVERFLOW']=variant
        cargo('test','--test','port_profiles',*profile)
        run_info=evidence['commands'][-1]
        assert run_info['passed'] and run_info['passed']==len(run_info['cases'])
        names[variant]=sorted(run_info['cases'])
    del env['PORT_OVERFLOW']
    evidence.setdefault('saved_markers',{})[arm]=names
    (crate/'tests/port_profiles.rs').unlink()

def webgame(arm=None):
    # Positive control in each arm (arm named), or a poisoned run (arm None).
    shutil.copyfile(oracle/'webgame.rs',crate/'tests/port_webgame.rs')
    try:
        if arm:
            cargo('test','--test','port_webgame')
            info=evidence['commands'][-1]
            assert info['passed']==1 and info['failed']==0
            evidence.setdefault('webgame',{})[arm]=info['cases']
            return []
        return _try('--test','port_webgame')
    finally:
        (crate/'tests/port_webgame.rs').unlink()

saved_profiles('rust')
webgame('rust')
