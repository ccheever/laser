"""Capture the five tests that call the device validator before creating a GPU."""
from pathlib import Path
import re

def render(gpu,run,cargo,scratch,laser,record):
    p=gpu/'device/src/validate.rs'
    old=p.read_text()
    hook=r'''
    if let Err(e)=&answer {
        let print=|bytes:&[u8]| bytes.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("DIRECT wg_render_refusal(frame: b\"{}\", index: {}, reason: b\"{}\")",
            print(&encode(frame)),e.command_index,print(e.reason.as_bytes()));
    }
'''
    at=old.index('    answer\n}',old.index('pub fn validate('))
    p.write_text(old[:at]+hook+old[at:])
    try:
        run('cargo','clean','--offline','--locked','-p','exact-gpu-device',cwd=gpu)
        # These five original fixture tests validate before device creation.
        cases = ['seeded_resolve_format_size_and_samples_are_refused',
                 'seeded_strip_missing_or_mismatched_index_is_refused',
                 'seeded_list_pipeline_declares_strip_index',
                 'seeded_nonindexed_draw_declares_strip_index',
                 'hostile_depth_bias_is_refused_before_execution']
        result=run(*cargo,'--test','render_modes','--','--exact',*cases,'--test-threads=1','--nocapture',cwd=gpu)
        assert all(case+' ... ok' in result or 'test '+case+' ... ' in result for case in cases)
        assert f'{len(cases)} passed' in result
    finally:
        p.write_text(old)
    rows=re.findall(r'DIRECT (.+)',result)
    assert rows
    dest=Path('oracle/render.txt')
    if record: dest.write_text('\n'.join(rows)+'\n')
    assert rows==dest.read_text().splitlines()
    parts=['vendor/base/007/checksum','vendor/base/007/radix','schema','types','lifecycle','pacing',
           'shader','wire','table','commands','bindings','compute','render','errors','validate','recorder','view']
    program='\n'.join((Path('vendor/device')/(name+'.lsrk')).read_text() for name in parts)
    program+='\n'+Path('oracle/render.lsrk').read_text()
    for i,row in enumerate(rows):
        program+=f'\npub fn test_wg_render_{i}() -> bool:\n\treturn {row}\n'
    dest=scratch/'render.lsrk'
    dest.write_text(program)
    from test_report import test_file
    assert test_file(run,laser,dest)==len(rows)
    dest.write_text(program.replace('pub fn test_wg_', '@export_abi\npub fn test_wg_'))
    run(laser,'build',dest,'--release','--lean','--target=wasm32','-o',scratch/'render.wasm')
    run('node','oracle/wasm.js',scratch/'render.wasm',str(len(rows)))
    return len(rows)
