"""Count actual K boundary calls. Never use this instrumented build for timing."""
import re


def profile(run, work, rust, target, laser, prepare, compile_frame, oracle):
    run(laser, 'build', 'rc.lsrk', '--release', '--lean', '--emit-abi', 'abi',
        '--static-lib', 'librc.a')
    bindings = work / ('joined-abi/joined.rs' if (work/'libjoined.a').is_file() else 'abi/rc.rs')
    text = bindings.read_text()
    names = re.findall(r'^pub fn (rc_\w+)\(', text, re.M)
    assert len(names) == len(set(names)) >= 27
    report = []
    for name in names:
        counter = 'COUNT_' + name.upper()
        text, num = re.subn(
            r'(^pub fn ' + name + r'\(.*?\{)$',
            r'\1\n    super::' + counter + '.fetch_add(1,std::sync::atomic::Ordering::Relaxed);',
            text, flags=re.M)
        assert num == 1
        text += ('\nstatic ' + counter +
                 ':std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);')
        report.append('println!("' + name + ',{}",' + counter +
                      '.load(std::sync::atomic::Ordering::Relaxed));')
    bindings.write_text(text + '\npub fn counts(){' + '\n'.join(report) + '}\n')
    overlay, _ = prepare(run, work, rust, target, laser)
    with (overlay/'game/render-core/src/lib.rs').open('a') as out:
        out.write('pub use rc_native::counts as rc_profile_counts;\n')
    main = (oracle/'frame_bench.rs').read_text()
    harness = work / 'counts.rs'
    harness.write_text(main[:main.rindex('}')] + '    rc_profile_counts();\n}\n')
    compile_frame(overlay, 'profile', harness)
    rows = run('./profile').splitlines()
    assert len(rows) == len(names)+1
    print('function,calls_in_1011_frames_and_setup')
    print(*rows[1:], sep='\n')
