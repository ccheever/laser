"""Replay focused committed cases on Lean-checked Wasm inside kmutate's copy."""
from pathlib import Path
import os,re,sys,tempfile,subprocess
import parts,signing

def body(name, file):
    return re.search(r'(?ms)^(?:pub )?fn '+name+r'\(.*?(?=^\S|\Z)',Path(file).read_text()).group()

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in s)+'"'

def focused(group):
    if group not in ("verify","manifest","symbols","activity","gradle","fixture","tool"):
        import focus
        return focus.program(group,literal)
    if group in ('verify','manifest','symbols'):
        selected=['apk','attribute','badge','scheme','exports','symbols','marker','expected_names']
    else: selected={'gradle':['gradle','gradle_text','gradle_path'],
              'activity':['activity','activity_plan','activity_text','activity_path'],
              'fixture':['hex','signed','bootstrap'],
              'tool':['product','size_text','tool']}[group]
    code=[Path('tool.lsrk').read_text(),body('base_digits','vendor/base/number.lsrk')]
    if group!='activity': code.append(body('at_copy_chunk','activity.lsrk'))
    if group in ('verify','manifest','symbols'):
        code += [Path(f+'.lsrk').read_text() for f in ('vendor/base/text','verify','manifest','symbols')]
        code += [body(n,'world_table.lsrk') for n in ('at_span','at_trim','at_letter')]
        code += [body('base_nibble','vendor/base/radix.lsrk'),body('at_end','game.lsrk'),body('test_at_zip_fail_atomic','oracle/state.lsrk')]
        code.append(Path('oracle/tables.lsrk').read_text())
        group='verify'
    elif group!='tool':
        code+=[body('at_span','world_table.lsrk'),body('at_eq','verify.lsrk')]
    if group=='fixture':
        code += [signing.source(), Path('delivery_fixture.lsrk').read_text(),Path('oracle/fixture_capacity.lsrk').read_text()]
        code += [Path('vendor/base/'+file+'.lsrk').read_text() for file in ('text','radix','digest')]
        code += [Path('vendor/base/json.lsrk').read_text().split('fn base_bad')[0]]
        code = ['\n'.join(l for l in text.splitlines() if not l.startswith('from ')) for text in code]
    if group=='gradle':
        code += [Path('native_views/gradle.lsrk').read_text(),body('test_at_gradle','oracle/state.lsrk')]
    if group=='activity': code.extend([Path('vendor/base/text.lsrk').read_text(),body('at_path_part','native_views/gradle.lsrk'),Path('activity.lsrk').read_text()])
    test=Path('oracle',group+'.lsrk')
    if test.exists(): code.append(test.read_text())
    rows=Path('oracle/parts.vec').read_text().splitlines()
    code += [fn for row,fn in zip(rows,parts.replay(literal)) if row.split(' ',1)[0] in selected]
    return code

def check(group):
    code=focused(group)
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        src=Path(tmp)/'sample.lsrk'
        wasm=Path(tmp)/'sample.wasm'
        src.write_text('\n'.join(code).expandtabs(2))
        subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--lean','-o',wasm],check=True)
        subprocess.run(['node','oracle/wasm.js',wasm],check=True,timeout=60)

check(sys.argv[1])
