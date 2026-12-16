"""Probe the CLI and Core Plan driver requests separately from execution."""
import hashlib
import json
import os
from pathlib import Path
import shutil
from test_report import checked


def probe(run, work):
    work.mkdir()
    cli = Path('vendor/contract/cli')
    syntax = Path('vendor/contract/syntax')
    for p in [cli/'shared.lsrk', cli/'shared/diagnostics.lsrk', *Path('vendor/base').glob('*.lsrk')]:
        shutil.copyfile(p, work/p.name)
    shutil.copyfile(cli/'driver/step.lsrk',work/'step.lsrk')
    lower = Path('vendor/contract/lower')
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    pieces = ['from "types.lsrk" import ClDiagnostic']
    pieces.extend((lower/'foundation'/(name+'.lsrk')).read_text() for name in ['bytes','error','warning_rank'])
    (work/'lower.lsrk').write_text('\n'.join(pieces))
    imports = '''from "number.lsrk" import base_digits
from "radix.lsrk" import base_nibble
from "text.lsrk" import base_compare, base_scalar, base_validate
'''
    parts = ['shared', 'lex/text', 'lex/lib', 'members/tool', 'steps/launch']
    (work/'launch.lsrk').write_text(imports+'\n'.join((syntax/(n+'.lsrk')).read_text() for n in parts))
    # Preserve the owner's Wasm join. Only the warning helper takes an arena.
    shared = (cli/'shared/compile_call.lsrk').read_text()
    assert shared.count('pub fn cli_compile_warnings(')==1
    core = Path('vendor/engine/core-plan')
    for name in ['run_types','run']:
        shutil.copyfile(core/'shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    due = ['from "run_types.lsrk" import CpRunLink', 'from "text.lsrk" import base_validate',
           'from "run.lsrk" import cp_run_link, cp_run_resolve']
    due.extend((core/'data'/(name+'.lsrk')).read_text() for name in ['terminal_reload','scheduled','data'])
    (work/'due.lsrk').write_text('\n'.join(due))
    sources = ['from "due.lsrk" import cp_session_data_due, cp_session_data_run_due, cp_session_data_visit, cp_session_data_defer',
               shared.replace('pub fn cli_compile_warnings(', 'fn cli_compile_warnings('),
               'from "diagnostics.lsrk" import cli_diagnostic']
    sources.extend((cli/'driver'/(name+'.lsrk')).read_text() for name in ['sequence','properties','compile'])
    lines = '\n'.join(sources).splitlines()
    entry = work/'driver.lsrk'
    entry.write_text('\n'.join(sorted(lines,key=lambda s:not s.startswith('from ')))+'\n'+
                     Path('oracle/contract_driver_tests.lsrk').read_text())
    wasm = work/'driver.wasm'
    laser = os.environ['LASER']
    meta = json.loads(run(laser,'build',entry,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
    assert meta['ok'] and meta['verification_mode']=='lean4'
    count = int(run('node','oracle/wasm.js',wasm))
    report = checked(json.loads(run(laser,'test',entry,'--json')),entry)
    assert count==report['passed']==7
    return dict(tests=count, wasm=count, arms=report['arms'], approved=meta['lean_approved'],
                residual=meta['lean_total']-meta['lean_approved'],
                hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(work.glob('*.lsrk'))})
