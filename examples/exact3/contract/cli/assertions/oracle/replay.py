from pathlib import Path
import os, subprocess, sys

def lit(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'

def generate(subject=None):
    families={'provenance_pass.lsrk':[],'seams.lsrk':[],'leases.lsrk':['lease'],'links.lsrk':['links'],'payloads.lsrk':['payload'],'vendor/lower/asserts.lsrk':['selection'],'matches.lsrk':['select','refs'],'turns.lsrk':['turnerr','turn'],'assert_flow.lsrk':['assert'],'page_pass.lsrk':['pageerr','pagepass'],'page_errors.lsrk':['pageerr'],'snapshots.lsrk':['message'],'why.lsrk':['blast'],'previews.lsrk':['preview'],'segment.lsrk':['segment'],'route_pages.lsrk':['typed','credit','path'],
              'vnext.lsrk':['assert','compare','format','derive','slot'],
              'assert_scenarios.lsrk':['finite','effect','turn','lift','snapshot']}
    lines=[]
    if subject in (None,'provenance_pass.lsrk'): lines.append(Path('provenance_test.lsrk').read_text())
    if subject in (None,'seams.lsrk'): lines.append(Path('seams_test.lsrk').read_text())
    if subject in (None,'leases.lsrk'): lines.append(Path('leases_test.lsrk').read_text())
    if subject in (None,'links.lsrk'): lines.append(Path('links_test.lsrk').read_text())
    if subject in (None,'payloads.lsrk'): lines.append(Path('payload_test.lsrk').read_text())
    if subject in (None,'vendor/lower/asserts.lsrk'): lines.append(Path('selection_test.lsrk').read_text())
    if subject in (None,'matches.lsrk'): lines.append(Path('matches_test.lsrk').read_text())
    if subject in (None,'turns.lsrk'): lines.append(Path('turns_test.lsrk').read_text())
    if subject in (None,'assert_flow.lsrk'): lines.append(Path('flow_test.lsrk').read_text())
    if subject in (None,'page_pass.lsrk'):
        from pass_cases import tests
        lines.extend([Path('pass_test.lsrk').read_text(),tests()])
    if subject in (None,'page_errors.lsrk'): lines.append(Path('errors_test.lsrk').read_text())
    if subject in (None,'snapshots.lsrk'): lines.append(Path('messages_test.lsrk').read_text())
    if subject in (None,'why.lsrk'): lines.append(Path('why_test.lsrk').read_text())
    if subject in (None,'previews.lsrk'): lines.append(Path('preview_test.lsrk').read_text())
    if subject in (None,'route_pages.lsrk'): lines.append(Path('pages_test.lsrk').read_text())
    if subject in (None,'vnext.lsrk'): lines.append(Path('values_test.lsrk').read_text())
    if subject in (None,'assert_scenarios.lsrk'): lines.append(Path('scenario_test.lsrk').read_text())
    paths=['pub fn test_cli_page_claims() -> bool:', '\tfacets no_gc, fuel',
           '\tvar words: FixedArray[u32,2048]=fixed_new()',
           '\tif not cli_page_begin(edit h: words.as_mut_slice()): return false']
    for i,line in enumerate(Path('vectors.tsv').read_text().splitlines()):
        kind,*args,want = line.split('\t')
        if subject and kind not in families[subject]: continue
        if kind=='path':
            mode,owner,pattern,raw,url,key,other=args
            paths.append(f'\tif not cli_check_page(mode: {mode},owner: {owner},pattern: {lit(pattern)},raw: {lit(raw)},url: {lit(url)},key: {lit(key)},other: {other},status: {want},edit h: words.as_mut_slice()): return false')
            continue
        lines += [f'pub fn test_cli_{kind}_{i}() -> bool:', '\tfacets no_gc, fuel']
        if kind=='lease':
            lines.append(f'\treturn cli_test_list(value: {lit(args[0])},expected: {lit(args[1])},status: {want})')
            continue
        if kind=='links':
            lines.append(f'\treturn cli_test_links(text: {lit(args[0])},raw: {lit(args[1])},name: {lit(args[2])},answer: {lit(args[3])},span: {want})')
            continue
        if kind=='payload':
            lines.append(f'\treturn cli_test_payload(value: {lit(args[0])},expected: {lit(want)})')
            continue
        if kind=='selection':
            lines.append(f'\treturn cli_check_selection(names: {lit(args[0])},fields: {lit(args[1])},expected: {lit(args[2])},count: {want})')
            continue
        if kind=='select':
            lines.append(f'\treturn cli_why_select(mode: {args[0]},owner: {lit(args[1])},name: {lit(args[2])},query: {lit(args[3])})=={want}')
            continue
        if kind=='refs':
            if len(bytes.fromhex(args[1]))!=int(want): raise ValueError('bad reference length')
            want=args[1]
            lines.append(f'\treturn cli_test_refs(events: {lit(args[0])},expected: {lit(want)})')
            continue
        if kind=='turnerr':
            lines.append(f'\treturn cli_check_turn_error(code: {args[0]},turns: {args[1]},index: {args[2]},action: {lit(args[3])},diff: {lit(args[4])},lhs: {lit(args[5])},rhs: {lit(args[6])},expected: {lit(want)})')
            continue
        if kind=='pagepass' or (kind=='pageerr' and subject=='page_pass.lsrk'):
            if kind=='pageerr':
                code=int(args[0])
                ident= ('route-pages-invalid-segment' if code<=5 or code==19 else 'route-pages-param-type' if code<=13 else 'route-pages-duplicate' if code==16 else 'route-pages-collision')
                want=('routes\0'+ident+'\0').encode().hex()+want
            lines.append(f'\treturn cli_test_page_message(code: {args[0]},index: {args[1]},name: {lit(args[2])},raw: {lit(args[3])},url: {lit(args[4])},owner: {lit(args[5])},expected: {lit(want)})')
            continue
        if kind=='pageerr':
            lines.append(f'\treturn cli_check_page_error(code: {args[0]},index: {args[1]},name: {lit(args[2])},raw: {lit(args[3])},url: {lit(args[4])},owner: {lit(args[5])},expected: {lit(want)})')
            continue
        if kind=='message':
            lines.append(f'\treturn cli_check_message(a: {lit(args[0])},b: {lit(args[1])},diff: {args[2]},expected: {lit(want)})')
            continue
        if kind=='blast':
            lines.append(f'\treturn cli_check_blast(comp: {lit(args[0])},target: {lit(args[1])},edges: {lit(args[2])},expected: {lit(want)})')
            continue
        if kind=='preview':
            lines.append(f'\treturn cli_preview_check(rows: {lit(args[0])},text: {lit(args[1])},expected: {lit(want)})')
            continue
        if kind=='assert' and subject in (None,'assert_flow.lsrk'):
            lines.append(f'\tif not cli_check_flow(lhs: {lit(args[0])},rhs: {lit(args[1])},expected: {lit(want)}): return false')
            if subject:
                lines.append('\treturn true')
                continue
        if kind in ('format','assert'):
            rhs=lit(args[1] if len(args)>1 else '')
            lines.append(f'\treturn cli_check_value(lhs: {lit(args[0])},rhs: {rhs},expected: {lit(want)},format: {str(kind=="format").lower()})')
            continue
        if kind=='snapshot':
            a,b,n,left=args
            lines.append(f'\treturn cli_check_snapshot(a: {a},b: {b},next: {n},left: {left},right: {want})')
            continue
        if kind=='turn':
            call=f'cli_eval_scenarios(turns: {args[0]},action: true)'
        elif kind=='effect':
            call=f'cli_assert_effect(name: {lit(args[0])},route: b"nav",call: {args[1]},routing: {args[2]})'
        elif kind=='lift':
            call=f'cli_assert_lifted(name: {lit(args[0])},orig: b"act",owned: false)'
        elif kind=='finite':
            call=f'cli_value_is_finite(s: {lit(args[0])})'
        elif kind=='compare':
            call=f'cli_assert_compare(lhs: {lit(args[0])},rhs: {lit(args[1])})'
        elif kind in ('slot','derive'):
            call=f'cli_assert_{kind}(name: {lit(args[0])})'
        elif kind=='segment':
            call = f'cli_validate_segment(raw: {lit(args[0])})'
        elif kind=='typed':
            call = f'cli_validate_typed_param(raw: {lit(args[1])},kind: {args[0]},variants: {lit("52656400626c756500")})'
        elif kind=='credit':
            call = f'cli_page_credit(total: {args[0]},count: {args[1]})'
        else:
            raise ValueError(kind)
        lines.append(f'\treturn {call}=={want}')
    if subject in (None,'route_pages.lsrk'): lines+=paths+['\treturn true']
    return '\n'.join(lines)+'\n'

if __name__=='__main__':
    source = Path('assertions.lsrk').read_text()
    Path('tests.lsrk').write_text(source+'\n'+generate())
    sys.exit(subprocess.call([os.environ['LASER'],'test','tests.lsrk']))

