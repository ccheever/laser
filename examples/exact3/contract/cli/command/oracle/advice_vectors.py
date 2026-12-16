"""Use the producers' syntax, warning and diagnostic keys unchanged."""
from pathlib import Path
import shutil

def provider(cli,work):
    shutil.copyfile(cli/'render/cap.lsrk',work/'cap.lsrk')
    root=cli/'vendor/contract'
    lex=(root/'syntax/lex/grammar_table.lsrk').read_text()
    entry=(root/'syntax/cursor/entry_session.lsrk').read_text()
    text=lex[lex.index('fn cs_matches('):lex.index('fn cs_table_index(')]
    text+=entry[entry.index('fn cs_p_exact_id('):entry.index('// Run the same boundary predicate')]
    (work/'retired.lsrk').write_text(text)
    lower=root/'lower/foundation'
    data=(lower/'bytes.lsrk').read_text()
    rank=(lower/'warning_rank.lsrk').read_text()
    preamble='from "text.lsrk" import base_validate, base_compare, base_find\n'
    provider=preamble+data[data.index('fn cl_text('):data.index('// A failed append')]
    provider+=rank[:rank.index('@export_abi\npub fn cl_warning_rank_rank')]
    (work/'warning_rank.lsrk').write_text(provider)

def prepare(rust,work):
    src=(rust/'contract/cli/src/build.rs').read_text()
    surface=src[src.index('    let refused = match &surfaces'):src.index('    if !json && !errors_only')]
    cap=src[src.index('            let compile_refused ='):src.index('            if json {',src.index('            let compile_refused ='))]
    header=Path(__file__).with_name('advice.rs').read_text()
    (work/'advice.rs').write_text(header.replace('ORIGINAL_SURFACE',surface).replace('ORIGINAL_CAP',cap))
    args=(work/'dev.args').read_text().splitlines()
    args[2]='advice.rs'
    args[4]='advice-ref'
    (work/'advice.args').write_text('\n'.join(args)+'\n')
    fixtures=[]
    for n in [0,1,19,20,21,30]:
        for leading in [0,2]:
            errors=[('bake-undeclared-data',i+1) for i in range(leading)]
            errors+=[('type-mismatch',3+i) for i in range(n)]
            decl=[('analyze-surface-declaration',50),('unreadable',51)]
            for state in range(3):
                fixtures.append((errors,decl,state))
            if n:
                fixtures.append((errors+[errors[-1],('type-hole',40),('analyze-read-after-assign',41)],decl,0))
                fixtures.append((errors+[errors[-1],('syntax-list-type',42)],decl,0))
    data=[' '.join([str(len(errors)),str(state)]+[f'{code}:{line}' for code,line in errors+decl]) for errors,decl,state in fixtures]
    (work/'advice.bin').write_text('\n'.join(data)+'\n')
    return fixtures

def generate(work,fixtures,output):
    import json
    from verify_vectors import literal
    from itertools import product
    rows=[Path(__file__).with_name('advice.in').read_text()]
    def test(key,expr):
        rows.append(f'pub fn test_cli_advice_{key}_{len(rows)}() -> bool:\n\treturn {expr}\n')
    for (errors,decl,state),answer in zip(fixtures,output.splitlines(),strict=True):
        leading,kept=answer.split(' ',1)
        ids=b''.join(code.encode()+b'\0' for code,_ in errors+decl)
        lines=bytes(line for _,line in errors+decl)
        test('errors',f'cli_advice_ids(ids: {literal(ids)},lines: {literal(lines)},expected: {literal(bytes(json.loads(kept)))},compiled: {len(errors)},surface: {state},words: {leading})')
    for flags in product([True,False],repeat=3):
        structured,quiet,stale=flags
        order=[1,2]
        if not quiet:
            if structured:order+=[3,4]+([5] if stale else [])
            else:order=[1,4]+([5,6] if stale else [])+[2,3]
        test('phases',f'cli_phase_check(json: {str(structured).lower()},quiet: {str(quiet).lower()},stale: {str(stale).lower()},phases: {literal(bytes(order))})')
    for kinds in [[],[0],[1],[2],[3],[0,2,1,1],[1,1,1],[1,2],[3,0,3,1,1,2,1],[1,0,3,2,1,0,2,3]]:
        web=kinds.index(3) if 3 in kinds else len(kinds)
        close=kinds.index(2) if 2 in kinds else len(kinds)
        keep=[i for i,k in enumerate(kinds) if k!=3]
        joined=len(kinds)
        if kinds.count(1)>1 and 2 in kinds:
            joined=min(kinds.index(1),close)
            keep=[i for i in keep if i==joined or kinds[i]==0]
        if 3 in kinds:keep.append(web)
        test('order',f'cli_order_check(kinds: {literal(bytes(kinds))},expected: {literal(bytes(keep))},web: {web},count: {kinds.count(3)},sites: {kinds.count(1)},close: {close},joined: {joined})')
    for code,msg,k in [('ordinary','',0),('lower-colour-one-scheme','colour',1),('lower-colour-one-scheme','these sites',2),('lower-symbol-platform','symbol blank on web too',3)]:
        test('kind',f'cli_build_warning_kind(id: {literal(code.encode())},message: {literal(msg.encode())})=={k}')
    (work/'advice_test.lsrk').write_text('\n'.join(rows))
