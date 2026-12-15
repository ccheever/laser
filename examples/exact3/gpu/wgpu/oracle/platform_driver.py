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
    path.write_text(text + '''
fn platform_reason(code:u32,value:u32,detail:&str)->String {
    let write=|dst:&mut [u8]| k::wg_platform_reason(code,value,detail.as_bytes(),dst).unwrap() as usize;
    let mut bytes=vec![0;write(&mut [])];
    assert_eq!(write(&mut bytes),bytes.len());
    String::from_utf8(bytes).unwrap()
}
''')


def example(gpu, scratch, run):
    examples = gpu/'wgpu/examples'
    original = (examples/'matched_wgpu.rs').read_text()
    a = original.index('    let dir =')
    b = original.index('    quads::check', a)
    (examples/'matched_k.rs').write_text(original[:a] + '''
    let arg = args.next();
    match wgpu_ffi::wg_fixture(true,arg.is_some()).unwrap() {
        0 => panic!("pass the baked fixture directory"), 1 => (), _ => unreachable!()
    }
    let dir=std::path::PathBuf::from(arg.unwrap());
    match wgpu_ffi::wg_fixture(false,args.next().is_some()).unwrap() {
        2 => panic!("assertion failed: args.next().is_none()"), 3 => (), _ => unreachable!()
    }
''' + original[b:])
    outcomes = {}
    for name in ('matched_wgpu', 'matched_k'):
        args = ['cargo','run','--offline','--locked','-p','exact-gpu-wgpu','--example',name,'--']
        run(*args, scratch, cwd=gpu)
        errors = []
        for params, msg in [((), 'pass the baked fixture directory'),
                            ((scratch, scratch), 'assertion failed: args.next().is_none()')]:
            out = run(*args, *params, cwd=gpu, expect=1)
            assert '\n'+msg+'\n' in out, out[-600:]
            errors.append(msg)
        outcomes[name] = dict(valid=True, refused=errors)
    return outcomes
