"""Run the original formatting expressions in the oracle, then replace them in the driver."""
from pathlib import Path
import re

# Rust template prefixes identify the expressions in the pinned sources.
reasons = [
    ('lib', 'no adapter;'), ('lib', 'device request refused;'),
    ('window', 'window frame latency {latency}'), ('submit', 'texture array layers exceed'),
    ('submit', 'resource exceeds device limit;'), ('submit', 'resource exceeds device limit or'),
    ('execute', 'timestamp readback mapping:'), ('execute', 'buffer readback mapping:'),
    ('execute', 'readback mapping:'), ('lib', 'device poll:'),
    ('lib', 'device error:'),
]


def expression(text, start):
    pattern = '"' + re.escape(start) + '[^"]*"'
    if not start.startswith('resource exceeds'):
        pattern = r'format!\(\s*' + pattern + r'\s*\)'
    match, = re.findall(pattern, text)
    return match


def harvest(src):
    statements = []
    for code, (module, prefix) in enumerate(reasons):
        expr = expression((src/(module+'.rs')).read_text(), prefix)
        if code==10: code=11
        expr=expr.replace('{error}', '{e}')
        numeric = code in (2, 3)
        values = '[0, 1, 3, 4, u32::MAX]' if numeric else '[0u32]'
        messages = '["", "device offline", "失敗"]' if '{e}' in expr else '[""]'
        statements.append(f'''
        for value in {values} {{
            let latency = value;
            let limit = value;
            for e in {messages} {{
                let expected = {expr};
                println!("VECTOR wg_check_platform(code: {code}, value: {{value}}, detail: b\\"{{}}\\", expected: b\\"{{}}\\")",
                         bytes(e), bytes(&expected));
            }}
        }}''')
    with (src/'harvest.rs').open('a') as out:
        out.write(r'''
#[allow(unused_variables)]
fn platform_vectors() {
    let bytes = |s: &str| s.bytes().map(|v| format!("\\x{v:02x}")).collect::<String>();
''' + ''.join(statements) + '''
    let default_limit = wgpu::Limits::default().max_inter_stage_shader_variables;
    for available in [0, 1, default_limit - 1, default_limit, default_limit + 1, u32::MAX] {
        println!("VECTOR wg_interstage(default_limit: {default_limit}, available: {available})=={}",
                 default_limit.min(available));
    }
}
''')


def install(src):
    for code, (module, prefix) in enumerate(reasons):
        if code==10: continue  # callback body installed in session.py
        path = src/(module+'.rs')
        text = path.read_text()
        expr = expression(text, prefix)
        value = {2:'latency', 3:'limit'}.get(code, '0')
        detail = '&e.to_string()' if '{e}' in expr else '""'
        path.write_text(text.replace(expr, f'crate::platform_reason({code},{value},{detail})'))
    path = src/'lib.rs'
    text, count = re.subn(r'wgpu::Limits::default\(\)\s*\.max_inter_stage_shader_variables\s*'
                          r'\.min\(adapter\.limits\(\)\.max_inter_stage_shader_variables\)',
                          'k::wg_interstage(wgpu::Limits::default().max_inter_stage_shader_variables,'
                          'adapter.limits().max_inter_stage_shader_variables).unwrap()', path.read_text())
    assert count == 1
    path.write_text(text + '\n' + Path('oracle/adapter/platform.rs').read_text())


def executable(gpu, run, name):
    import json
    artifacts = run('cargo','build','--offline','--locked','-p','exact-gpu-wgpu',
                    '--example',name,'--message-format=json',cwd=gpu)
    binary, = [v['executable'] for v in
        (json.loads(line) for line in artifacts.splitlines() if line.startswith('{'))
        if v.get('executable') and v['target']['name']==name]
    return binary


def stock_example(gpu, scratch, run):
    # Keep the actual stock-linked binary across intervening Cargo cleans.
    import shutil
    shutil.copy(executable(gpu, run, 'matched_wgpu'), scratch/'matched_stock')


def example(gpu, scratch, run):
    import os, random, shutil, tempfile
    examples = gpu/'wgpu/examples'
    shutil.copy('oracle/adapter/matched.rs', examples/'matched_k.rs')
    binaries = {'stock':scratch/'matched_stock'}
    for name in ('matched_wgpu', 'matched_k'):
        binaries[name] = executable(gpu, run, name)

    def observe(name, args, success):
        out = run(binaries[name], *args, cwd=gpu, expect=0 if success else 1)
        if success:
            return 'checked'
        # Compare the entire public panic payload, excluding source location and PID.
        msg, = re.findall(r'panicked at [^\n]+:\n([^\n]+)', out)
        return msg

    rng = random.Random(20261215)
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        root = Path(tmp)
        cases = [((),False), ((scratch,),True), ((scratch,scratch),False),
                 ((root/'missing',),False), ((scratch/'wgpu.frame',),False)]
        cases.append(((scratch,b'\xff'),False))
        for suffix in [' ', 'µ', '🦊', 'a'*180]:
            path = root/(str(rng.getrandbits(64))+suffix)
            path.mkdir()
            shutil.copy(scratch/'wgpu.frame',path)
            cases.extend([((path,),True), ((path, *(['extra']*rng.randint(1,6))),False)])
        outcomes = {}
        for name in binaries:
            outcomes[name] = [observe(name, args, ok) for args,ok in cases]
        assert outcomes['stock']==outcomes['matched_wgpu']==outcomes['matched_k'], outcomes
        assert outcomes['matched_wgpu'][:3]==['pass the baked fixture directory','checked',
                                             'assertion failed: args.next().is_none()']
        for flag, args, marker in [('WG_BYPASS',(scratch,),'WG_BYPASS wg_example'),
                                   ('WG_CHANGE_ANSWER',(),'WG_CHANGED wg_example')]:
            os.environ[flag]='wg_example'
            try:
                out=run(binaries['matched_k'],*args,cwd=gpu,expect=1)
                assert marker in out
                if flag=='WG_CHANGE_ANSWER':
                    assert '\nqass the baked fixture directory\n' in out
            finally:
                del os.environ[flag]
        return dict(drivers=list(binaries),compared=len(cases),successes=sum(ok for _,ok in cases),
                    missing=outcomes['matched_k'][0],extra=outcomes['matched_k'][2],
                    bypass_refused=True,changed_message_observed=True)


def no_adapter_build(gpu, scratch, run, mixed):
    """Suppress all physical backends at the instance boundary in both copies."""
    import shutil
    src = gpu/'wgpu/src/lib.rs'
    main = gpu/'wgpu/examples/matched_k.rs'
    before = src.read_text()
    needle = 'Self::on(wgpu::Instance::default(), None, requested, false).await'
    assert before.count(needle) == 1
    try:
        src.write_text(before.replace(needle, '''
        let mut desc=wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends=wgpu::Backends::empty();
        Self::on(wgpu::Instance::new(desc), None, requested, false).await'''))
        if mixed:
            shutil.copy('oracle/adapter/matched.rs', main)
        names = ['matched_wgpu','matched_k'] if mixed else ['matched_wgpu']
        for name in names:
            target = name if mixed else 'stock'
            shutil.copy(executable(gpu,run,name), scratch/('disabled_'+target))
    finally:
        src.write_text(before)
        if mixed:
            main.unlink(missing_ok=True)


def no_adapter_compare(scratch, run):
    import os
    from example_trace import panic
    drivers = ['stock','matched_wgpu','matched_k']
    cases = [(), (scratch,), (scratch,scratch), (scratch/'missing',), (b'ex\xff',)]
    baseline = None
    for driver in drivers:
        exe = scratch/('disabled_'+driver)
        for args in cases:
            msg = panic(run(exe,*args,expect=1))
            assert 'Result::unwrap()' in msg and 'no adapter; fix: install a GPU driver' in msg, msg
            if baseline is None:
                baseline = msg
            assert msg == baseline, (driver,args,msg,baseline)
    # Both generated answers must be consumed even on a host without a GPU.
    checked=[]
    for op in ['wg_example','wg_platform_reason']:
        for flag in ['WG_BYPASS','WG_CHANGE_ANSWER']:
            os.environ[flag]=op
            try:
                bypass = flag == 'WG_BYPASS'
                out=run(exe,expect=0 if not bypass and op=='wg_example' else 1)
                if bypass:
                    assert 'WG_BYPASS '+op in out and 'ContractViolation' in out
                else:
                    assert 'WG_CHANGED '+op in out
                    if op=='wg_platform_reason':
                        assert panic(out)==baseline.replace('no adapter','oo adapter',1)
                checked.append(flag+'='+op)
            finally:
                del os.environ[flag]
    return dict(drivers=drivers,cases=len(cases),payload=baseline,controls=checked)


def comparison(src):
    arms = []
    for index, (module, prefix) in enumerate(reasons):
        expr = expression((src/(module+'.rs')).read_text(), prefix)
        arms.append(f'{11 if index==10 else index} => {expr}.to_string(),')
    with (src/'lib.rs').open('a') as out:
        out.write(Path('oracle/adapter/platform.rs').read_text())
        out.write('''
fn reference_reason(code:u32, value:u32, e:&str) -> String {
    let error=e;
    let latency=value;
    let limit=value;
    match code {
''' + '\n'.join(arms) + '''
        _ => unreachable!(),
    }
}
''')
        out.write(Path('oracle/random_platform.rs').read_text())
