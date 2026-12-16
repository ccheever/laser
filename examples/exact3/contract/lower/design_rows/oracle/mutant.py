"""Run differential cases for one implementation file on a mutated copy."""
from pathlib import Path
import re, sys
from replay import emit

here=Path(__file__).resolve().parent

def select(group,k,data):
    tests=emit(k,data)+'\n'+(here/'negative.lsrk').read_text()
    tests+='\n'+(here/'storage.lsrk').read_text()
    tests+='\n'+(here/'ownership.lsrk').read_text()
    tests+='\n'+(here/'calls.lsrk').read_text()
    tests+='\n'+(here/'services.lsrk').read_text()
    tests+='\n'+(here/'providers.lsrk').read_text()
    tests+='\n'+(here/'typing.lsrk').read_text()
    tests+='\n'+(here/'loan.lsrk').read_text()
    tests+='\n'+(here/'authored.lsrk').read_text()
    tests+='\n'+(here/'answers.lsrk').read_text()
    tests+='\n'+(here/'preview.lsrk').read_text()
    tests+='\n'+(here/'checks.lsrk').read_text()
    # The complete graph is checked separately. Trim unreachable declarations
    # to avoid compiling unrelated providers on every single mutation.
    chunks=re.split(r'(?=^(?:@export_abi\n)?(?:pub )?(?:fn |const |record |sum ))', (k+tests).replace('@export_abi\n',''),flags=re.M)
    blocks={}
    for chunk in chunks:
        match=re.match(r'(?:pub )?(?:fn |const |record |sum )(\w+)',chunk)
        if match: blocks[match[1]]=chunk
    roots=[]
    for name,b in blocks.items():
        if not name.startswith('test_cl_design_rows_'):continue
        if name=='test_cl_design_rows_preview':
            if group=='preview':roots.append(name)
            continue
        if group=='preview':continue
        if group=='retention':
            if re.search(r'cl_rows_(typing_eq|snapshot|stale|fonts_of|expanded|kept|literal_ty|typed|whole|grouped|occurrences|component|font_class)\(', b):
                roots.append(name)
            continue
        if group=='checks':
            if 'cl_dr_ask_test(' in b:roots.append(name)
            continue
        if group=='query':
            if any(s in b for s in ('cl_rows_refold(', 'cl_rows_judge(', 'cl_rows_service(', 'cl_rows_reach(', 'cl_rows_left_reaches(', 'cl_rows_reached(', 'cl_rows_before(', 'cl_rows_request(', 'cl_rows_check(', 'cl_rows_first_failing(', 'cl_rows_review(')):roots.append(name)
            continue
        if group=='answers':
            if any(s in b for s in ('cl_dr_family_test(', 'cl_rows_messages(', 'cl_rows_declared(', 'cl_rows_measure(', 'cl_rows_style(')):roots.append(name)
            continue
        if group=='authored':
            if any(s in b for s in ('cl_rows_document(',)):roots.append(name)
            continue
        if group=='loan':
            if any(s in b for s in ('cl_rows_lend(',)):roots.append(name)
            continue
        if group=='typing':
            if any(s in b for s in ('cl_rows_types(', 'cl_rows_lexical(', 'cl_rows_unify(')):roots.append(name)
            continue
        if group=='providers':
            if any(s in b for s in ('cl_rows_class(', 'cl_rows_theme(')):roots.append(name)
            continue
        if group=='services':
            if 'cl_rows_review(' in b or 'cl_rows_service(' in b:roots.append(name)
            continue
        if group=='calls':
            if 'cl_rows_calls(' in b:roots.append(name)
            continue
        if group in ('identity','tokens'):
            if any(s in b for s in ('cl_rows_identify(', 'cl_rows_select(', 'cl_rows_folded(', 'cl_rows_capture(', 'cl_rows_leaf_order(')):roots.append(name)
            continue
        storage=any(s in b for s in ('cl_rows_materialize(', 'cl_rows_font_step(', 'cl_rows_program('))
        if storage:
            if group=='storage':roots.append(name)
            continue
        if group=='storage': continue
        if group in ('control_roles','diagnostics') and ('cl_control_roles' in b or
                re.search(r'cl_dr_(hold|walk|contrast|valid|collect|publish|control|values|accent|element)\(',b)):roots.append(name)
        elif group=='inherit' and 'cl_theme_inherit' in b:roots.append(name)
        elif group not in ('control_roles','diagnostics','inherit') and 'cl_rows_' in b and 'cl_rows_unify(' not in b:roots.append(name)
    assert roots
    needed=set()
    todo=roots.copy()
    while todo:
        n=todo.pop()
        if n in needed:continue
        needed.add(n)
        todo.extend(set(re.findall(r'\b\w+\b',blocks[n])).intersection(blocks)-needed)
    code=chunks[0]+'\n'.join(b for n,b in blocks.items() if n in needed)
    code='\n'.join(line for line in code.splitlines() if not line.startswith('from ') or len(re.findall(r'\b'+line.split()[-1]+r'\b',re.sub(r'//.*','',code)))>1)+'\n'
    records=data.removesuffix('\n').split('\n')
    indices=[name.removeprefix('test_cl_design_rows_') for name in roots]
    vectors=''.join(records[int(i)]+'\n' for i in indices if i.isdigit())
    return code,vectors


if __name__=='__main__':
    import shutil, tempfile
    from check import env, laser, parent, run, source, work
    with tempfile.TemporaryDirectory(dir=work) as path:
        p=Path(path)
        shutil.copyfile(parent/'types.lsrk',p/'types.lsrk')
        code,_=select(env['DR_FILE'],source(),(here/'vectors.jsonl').read_text())
        # Expose just this file's replay tests on wasm. The native
        # parity stage uses the same program and expected answers.
        wasm = re.sub(r'^pub fn test_cl_design_rows_', '@export_abi\npub fn test_cl_design_rows_',code,flags=re.M)
        (p/'suite.lsrk').write_text(wasm)
        count=wasm.count('@export_abi\n')
        assert count
        print(run(laser,'build','suite.lsrk','--target=wasm32','-o','suite.wasm',cwd=p))
        print(run('node',here/'wasm.js',count,cwd=p))
        if sys.argv[1:]==['fast']: sys.exit(0)
        print(run(laser,'test','suite.lsrk','--pilot-fuel','200000000',cwd=p))
