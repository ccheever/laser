import mmap
import os
import re
import shutil
import subprocess as sp
from pathlib import Path


def adapter(work, tree, root):
    # The generated FFI is an independent crate. The original syntax
    # crate forbids unsafe code and keeps that restriction.
    dst = work/'syntax/src'
    shutil.copytree(tree/'contract/syntax/src', dst, dirs_exist_ok=True)
    lex = dst/'lex_raw.rs'
    original = lex.read_text()
    start = original.index('pub fn scan_raw(')
    stop = original.index('\n}', start)+2
    lex.write_text(original[:start] + (root/'oracle/adapter/scan.rs').read_text() + original[stop:])
    sp.run(['rustc', '--edition=2024', '--crate-type=rlib', '--crate-name', 'vnext_ffi',
            'abi/scanner.rs', '-L', 'native=.', '-l', 'static=scanner', '-o', 'libvnext_ffi.rlib'],
           cwd=work, check=True)
    env = dict(os.environ, VNEXT_STAGE=str(work),
               RUSTC_WORKSPACE_WRAPPER=str(root/'oracle/adapter/wrapper.py'))
    flags = env.pop('RUSTDOCFLAGS','').split()
    if 'CARGO_ENCODED_RUSTDOCFLAGS' in env:
        flags = env['CARGO_ENCODED_RUSTDOCFLAGS'].split('\x1f')
    env['CARGO_ENCODED_RUSTDOCFLAGS'] = '\x1f'.join(flags+['-L','dependency='+str(work)])
    return env


def suite(work, tree, env, name, args):
    cmd = ['cargo', 'test', '--locked', '--offline', *args, '--', '--test-threads=1']
    if args[-1]=='it': cmd.extend(['llp1259::','llp1261::'])
    log = work/(name+'.log')
    with log.open('w') as out:
        p = sp.run(cmd, cwd=tree, env=env, stdout=out, stderr=sp.STDOUT)
    text = log.read_text()
    results = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)', text, re.M)
    if not results or p.returncode not in (0, 101) or (p.returncode == 101) != any(
            status == 'FAILED' for _,status in results):
        raise RuntimeError(name+'\n'+text[-2000:])
    return dict(command=' '.join(cmd), exit=p.returncode, passed=sum(s=='ok' for _,s in results),
                failures=[test for test,s in results if s=='FAILED'], run=[t for t,_ in results])


def compare(work, tree, root):
    tests = {'vnext':['-p','contract','--test','vnext'],
             'it':['-p','contract','--test','it'],
             'dependent':['-p','exact-agent-mcp']}
    baseline = {k:suite(work,tree,os.environ,'stock-'+k,v) for k,v in tests.items()}
    env = adapter(work,tree,root)
    actual = {k:suite(work,tree,env,'joined-'+k,v) for k,v in tests.items()}
    assert actual == baseline, (actual,baseline)
    for name in ['stock-vnext', 'joined-vnext']:
        log = (work/(name+'.log')).read_text()
        assert log.count('unrepresented style alternative for style.transition') == 2
        assert 'apps/shop/app.contract drifted from ' in log
        assert 'regions.style-binding.computed' in log
    return actual


def check_binaries(work, tree, suites):
    # The real integration binaries must reference the generated export.
    # An unused dependency may be dead-stripped in the zero-test targets.
    linked = {}
    for key in suites:
        for arm in ('stock', 'joined'):
            log = (work/f'{arm}-{key}.log').read_text()
            targets = re.findall(r'^ +Running (tests/.*?) \((.*)\)$', log, re.M)
            assert targets, key
            for name, binary in targets:
                with (tree/binary).open('rb') as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as data:
                    assert (data.find(b'laser_cli_vnext_page') >= 0) == (arm=='joined'), (arm,name)
            if arm=='joined':
                linked[key] = [name for name,_ in targets]
    return linked


if __name__ == '__main__':
    print(compare(Path(os.environ['TMPDIR']),Path(os.environ['RUST_TREE']),Path.cwd()))
