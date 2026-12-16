"""Compile the mutated implementation with the same prerequisites and Rust vectors."""
import os, re, subprocess, sys
from pathlib import Path
from join import join

copy=Path.cwd()
root=Path(os.environ['EXPR_ROOT'])
# Resolve shared web dependencies relative to the checkout.
file=os.environ['EXPR_FILE']
os.chdir(root)
full=join(copy)
changed=(copy/file).read_text()
if file=='paint.lsrk':
    from combined import assemble
    assemble(copy)
    joined=(copy/'webjoined.lsrk').read_text()
    original=Path(file).read_text().expandtabs(2)
    assert original in joined
    code=joined.replace(original,changed.expandtabs(2))
elif file in ['frames.lsrk','dataset_map.lsrk']:
    original=Path(file).read_text().split('\n',1)[1]
    assert original in full
    code=full.replace(original,changed.split('\n',1)[1])
elif file in ['plan_inputs.lsrk','walk.lsrk','finish.lsrk','entry.lsrk','expr.lsrk','dataset_turn.lsrk','scope.lsrk','page.lsrk','arguments.lsrk','group.lsrk']:
    original=Path(file).read_text()
    if file=='plan_inputs.lsrk':
        original=original.split('\n',2)[2]
        changed=changed.split('\n',2)[2]
    assert original in full
    code=full.replace(original,changed)
else:
    files=['number_rows.lsrk']
    if file=='chunk.lsrk': files.append('expr_script.lsrk')
    if file=='dataset.lsrk': files.append('expr_print.lsrk')
    if file not in files: files.append(file)
    code='\n'.join((copy/f).read_text() if f==file else Path(f).read_text() for f in files)
    code=re.sub(r'^from .*','',code,flags=re.M)
    def decl(name):
        return re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',full)[0]
    deps=['base_scalar','base_validate']
    if file in ['expr_print.lsrk','dataset.lsrk']:
        deps+=['plan_bytecode_js_binary_operator','num_unsigned','num_ascii','num_bytes']
    if file=='dataset.lsrk':
        deps+=['base_escape','BASE_JSON_HEX']
    if file=='dataset_format.lsrk':
        numbers=full[:full.index('const PLAN_NONE')]
        # The standalone number formatter never imports the frame descriptor table.
        code=re.sub(r'^from .*','',numbers,flags=re.M)+decl('base_scalar')+'\n'+decl('base_validate')+'\n'+code
    else:
        code='from "types.lsrk" import WebSpan\n'+'\n'.join([decl(n) for n in deps]+[code])
if file in ('plan_inputs.lsrk','scope.lsrk','page.lsrk'):
    # Compile the complete transitive closure of this file's exports. Do
    # not rebuild unrelated number printers and lowering for every fault.
    decl=r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+)\b[^\n]*(?:\n\t[^\n]*)*'
    blocks={m[1]:m[0] for m in re.finditer(decl,code)}
    wanted=set(re.findall(r'(?m)^pub fn (\w+)',changed))
    wanted.add("web_number_rows")
    if file=="plan_inputs.lsrk": wanted.add("web_dataset_reads")
    while True:
        tokens=set(re.findall(r'\b\w+\b','\n'.join(blocks[name] for name in wanted)))
        extra=(tokens & blocks.keys())-wanted
        if not extra: break
        wanted.update(extra)
    imports=[line for line in code.splitlines() if line.startswith('from ') and
             set(line.split(' import ')[1].split(', ')) & tokens]
    code='\n'.join(imports+[block for name,block in blocks.items() if name in wanted])+'\n'
if "base_unit(" not in code: code=code.replace('from "radix.lsrk" import base_hex4_strict',"")
if "WebSpan(" not in code: code=code.replace('from "types.lsrk" import WebSpan',"")
if "base_display(" not in code: code=code.replace('from "number.lsrk" import base_display',"")
if file=='expr.lsrk':
    code+='\n'+Path('oracle/reader_probe.lsrk').read_text()
path=copy/'mutant.lsrk'
path.write_text(code)
wasm=copy/'case.wasm'
options=['--dev'] if 'fast' in sys.argv else ['--release','--lean']
subprocess.run([os.environ['LASER'],'build',path,*options,'--target=wasm32','-o',wasm],check=True)
subprocess.run([os.environ.get('EXPR_NODE','node'),'oracle/wasm.mjs',wasm,'partial'],check=True,timeout=120)
