"""Replay the inputs of the docs tests. No compiler results are fabricated."""
import os, shutil
from collections import Counter
from command_replay import lit

def source(root, work, rust, vectors):
    oracle = root/'oracle'
    for name in ['block.lsrk', 'previous.lsrk']:
        shutil.copyfile(oracle/name, work/name)
    src = ['from "block.lsrk" import CliVDocBlock','from "previous.lsrk" import cli_v_previous']
    src += [(root/(name+'.lsrk')).read_text() for name in ['bytes','writer','guides','recipes','oracle/documents','oracle/retired']]
    src[2]=src[2].replace('import base_validate','import base_validate, base_find')
    for i, row in enumerate(vectors.splitlines()):
        kind, name, n, value = row.split('\t')
        body = lit('' if value=='-' else bytes.fromhex(value).decode())
        if kind=='doc':
            text = (rust/'contract/reference/docs'/name).read_text()
            call = f'cli_v_doc_check(src: {lit(text)}, expected: {body}, count: {n})'
        elif kind=='retired':
            call = f'cli_v_retired_check(name: {lit(name)}, flags: {n})'
        elif kind=='recipe':
            call = f'cli_v_recipe_check(name: {lit(name)}, expected: {body}, count: {n})'
        else:
            assert kind=='pattern'
            call = f'cli_v_pattern_check(name: {lit(name)}, expected: {body})'
        src.append(f'pub fn test_cli_docs_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

def terms(rust, doc):
    original = (rust/'contract/cli/tests/it/vocab/entries.rs').read_text()
    words = original.split('for forbidden in ',1)[1].split('] {',1)[0]+']'
    (doc/'terms.rs').write_text(words+'\n')

def check(root,work,rust,run,report):
    oracle = root/'oracle'
    doc = work/'documents'
    doc.mkdir(exist_ok=True)
    terms(rust,doc)
    shutil.copy(oracle/'documents.rs',doc)
    link = doc/'it'
    if link.is_symlink(): link.unlink()
    link.symlink_to(rust/'contract/cli/tests/it')
    run(2,'env','CARGO_MANIFEST_DIR='+str(rust/'contract/cli'),'rustc','--edition=2021','-Adead_code','-O','documents/documents.rs','-o','docs_oracle')
    vectors = run(2,'./docs_oracle')
    assert vectors==(oracle/'document-vectors.tsv').read_text()
    rows=[line.split('\t') for line in vectors.splitlines()]
    report['guide_inputs']=dict(Counter(r[0] for r in rows),blocks=sum(int(r[2]) for r in rows if r[0] in ('recipe','doc')),
                                retired_matches={r[1]:int(r[2]) for r in rows if r[0]=='retired' and int(r[2])})
    assembled=run(2,'./docs_oracle','assemble')
    assert assembled==(oracle/'assembly.tsv').read_text()
    count,body=assembled.strip().split('\t')
    report['guide_inputs']['assembled_routes']=int(count)
    app=bytes.fromhex(body).decode()
    code=source(root,work,rust,vectors)
    code+=f'\nconst CLI_V_NAV_EXPECTED: Slice[u8]={lit(app)}\nconst CLI_V_NAV_ROUTES: u32={count}\n'
    code+=(oracle/'navigation.lsrk').read_text()
    (work/'docs_tests.lsrk').write_text(code)
    laser=os.environ['LASER']
    run(1,laser,'build','docs_tests.lsrk','--release','--lean','--static-lib','libdocs_tests.a')
    run(2,laser,'test','docs_tests.lsrk','--pilot-fuel','500000000')
    for old,new in [('0..<(depth+2)','0..<(depth+1)'),('depth>skip or','depth<skip or'),('if end>pos and src[pos]==35','if end>pos and src[pos]!=35'),('marker=pos+12','marker=pos+11'),('b"ExactModule", start:', 'b"ExactModules", start:')]:
        assert code.count(old)==1
        (work/'docs_fault.lsrk').write_text(code.replace(old,new))
        run(2,laser,'test','docs_fault.lsrk','--pilot-fuel','500000000',mutant=True)
