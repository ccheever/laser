from pathlib import Path
import json

def harvest(root, work, run):
    src=root/'web/src'
    def block(file, start, end='\n}'):
        body=(src/file).read_text()
        at=body.index(start)
        return body[at:body.index(end,at)+len(end)]
    for f in ['sources-pages.js','sources-keyed.js','cache-equal.js']:
        (work/f).write_bytes((src/f).read_bytes())
    parts=[Path('oracle/pages.rs').read_text(),
           block('events.rs','pub(crate) fn replace_once('),
           block('sources.rs','fn replace_section('),
           'mod routes {',block('routes.rs','pub(crate) fn select_template('),'}',
           'mod bindings {',block('bindings.rs','pub(crate) const EQUALITY:', ';'),'}',
           'mod expr { pub struct Helper;',block('expr_helpers.rs','macro_rules! measure_value'),
           'impl Helper {',block('expr_helpers.rs','pub(crate) const fn measure_value()', '\n    }'),'}}',
           'mod exact_plan { pub mod bytecode {',block('../..'+'/plan/src/strings.rs','pub const MAX_STRING:', ';')]
    for name in ['MAX_VALUE_NODES','MAX_VALUE_DEPTH','MAX_VALUE_BYTES','MAX_LIST_STEPS']:
        parts.append(block('../../plan/src/bytecode.rs','pub const '+name+':',';'))
    parts+=['}}','mod pages {use super::*;',block('sources_pages.rs','const RUNTIME:', ';'),
            block('sources_pages.rs','pub(crate) fn page_helpers('),
            block('sources_pages.rs','pub(super) fn members('),
            block('sources_pages.rs','pub(super) fn wire('),'}']
    (work/'pages.rs').write_text('\n'.join(parts))
    run('rustc','--edition=2021','-O',work/'pages.rs','-o',work/'pages')
    return run(work/'pages')

def lit(hexdata):
    return 'b'+json.dumps(bytes.fromhex(hexdata).decode())

def tests():
    result=[]
    for i,line in enumerate(Path('oracle/pages.tsv').read_text().splitlines()):
        op,keyed,app,raw,expected=line.split('\t')
        args=''
        if op=='pages_emit': args=f'runtime: {lit(raw)}, keyed: {keyed}, '
        elif op=='members': args=f'gates: {lit(raw)}, '
        else: op='page_helpers'
        call=f'web_sources_{op}({args}app: {app}, edit dst: dst.as_mut_slice())'
        ok=expected[0]=='+'
        n=len(expected[1:])//2
        size=max(n,len(raw)//2+1024)
        test=f"""pub fn test_web_sources_page_{i}() -> bool:
\tvar dst: FixedArray[u8,{size}]=fixed_new()
\tlet n={call}
"""
        if ok:
            test+=f'\treturn n=={n} and dst.as_slice().eq_at(0,{lit(expected[1:])})\n'
        else:
            test+=f'\tif n> -10 or n< -20: return false\n\tlet m=web_sources_error(code: n, edit dst: dst.as_mut_slice())\n\treturn m=={n} and dst.as_slice().eq_at(0,{lit(expected[1:])})\n' 
        result.append(test)
    return '\n'.join(result)
