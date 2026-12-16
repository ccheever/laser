"""Build the separate process reader and digest archives for the joined host."""
import hashlib
import json
from pathlib import Path
import shutil


def build(run, laser, folder, group_source, paths):
    """The two K archives alone, with the Lean check: no Rust."""
    root = Path('process')
    deps = [root / p for p in (root/'services').read_text().splitlines() if p]
    digest = root/'vendor/base/digest.lsrk'
    for name in ('text.lsrk', 'number.lsrk', 'fields.lsrk'):
        assert (root/'vendor/base'/name).read_bytes() == (folder/name).read_bytes()
    group_source(folder, 'nested', paths + deps)
    shutil.copy(digest, folder)
    report = dict(sources={str(p): hashlib.sha256(p.read_bytes()).hexdigest()
                           for p in [*deps, digest]})
    for name, abi, prefix in [('nested', 'nestedabi', ['--symbol-prefix','nested_']),
                               ('digest', 'hashabi', [])]:
        cmd = [laser,'build',name+'.lsrk','--release','--lean',*prefix,
               '--static-lib','lib'+name+'.a','--emit-abi',abi,'--json']
        build = json.loads(run(cmd, cwd=folder))
        assert build['ok'] and build['verification_mode'] == 'lean4'
        report[name] = dict(command='laser '+' '.join(cmd[1:]), approved=build['lean_approved'],
                            residual=build['lean_total']-build['lean_approved'])
    return report


def check(run, laser, folder, group_source, paths):
    root = Path('process')
    report = build(run, laser, folder, group_source, paths)
    template = (root/'oracle/joined_probe.rs').read_text()
    driver = (root/'oracle/adapter/configuration.rs').read_text()
    assert template.count('// DRIVER') == 1
    src = template.replace('mainabi/', 'abi/').replace('// DRIVER',driver)
    cases = []
    for line in (root/'oracle/vectors.json').read_text().splitlines():
        kind, data, *fields = json.loads(line)
        if kind == 'channel':
            expected, = fields
            inp = str(list(data.encode()))
            n = expected if isinstance(expected,int) else len(expected.encode())
            cases.append('assert_eq!(nested::ffi::lo_process_channel(&'+inp+',true,&mut events,&mut text,&mut dst).unwrap(),'+str(n)+');')
            if n >= 0:
                cases.append('assert_eq!(&dst[..'+str(n)+'],&'+str(list(expected.encode()))+');')
    assert cases
    setup = 'let mut events=[0u32;8192]; let mut text=[0u8;8192]; let mut dst=[0u8;8192];'
    assert src.count('fn main(){') == 1
    src = src.replace('fn main(){', 'fn main(){\n'+setup+'\n'+'\n'.join(cases)+'\n')
    (folder/'services.rs').write_text(src)
    cmd = ['rustc','--edition=2021','-O','services.rs','-L','.','-lstatic=loop',
           '-lstatic=nested','-lstatic=digest']
    run(cmd,cwd=folder)
    report['command'] = ' '.join(cmd)+' && ./services'
    report['probe'] = run(['./services'],cwd=folder).strip()
    report['channel_cases'] = sum('lo_process_channel' in case for case in cases)
    return report
