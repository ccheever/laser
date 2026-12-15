"""Convert committed Rust observations to calls, never derive expected policy in K."""
import json
from pathlib import Path
import join

def flag(value):
    return str(value).lower()

def octets(data):
    if isinstance(data, str):
        data = data.encode()
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def function(name, lines):
    return 'pub fn test_apple_'+name+'() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(lines+['return true'])+'\n'

def check(test):
    return 'if not ('+test+'): return false'

def array(name, data):
    return [f'var {name}: FixedArray[u32, {len(data)}]=fixed_new()']+[
        f'{name}[{i}]={v}' for i,v in enumerate(data) if v]

def names(cases):
    statements = [
        'var rows: Arena[AppleIdentifier]=arena_new(0)',
        'var data: Arena[u8]=arena_new(0)',
        'var since=AppleCursor(incarnation: 0, epoch: 0)',
        'var next: u32=0']
    for _,since,stamp,visits,progress,updates in cases:
        inc,ep=since or (0,0)
        statements.append(check(f'since.incarnation=={inc} and since.epoch=={ep}'))
        prior=0
        assert len(visits)==len(progress)
        for (slot,node,name),n in zip(visits,progress):
            if n==prior:
                code=0
            else:
                assert n==prior+1
                s,i,t=updates[prior]
                assert s==slot and i==node and (t is None or t==name)
                code=2 if t is None else 1
            statements.append(check(f'apple_identifier_visit(edit rows:, edit data:, slot: {slot}, node: {node}, name: {octets(name)}, excess: false)=={code}'))
            prior=n
        if stamp:
            inc,ep=stamp
            call=f'apple_identifier_finish(edit rows:, edit data:, edit since:, edit next:, incarnation: {inc}, epoch: {ep})'
            for slot,node,text in updates[prior:]:
                assert node==0 and text is None
                statements.append(check(f'{call}=={slot+1}'))
            statements.append(check(f'{call}==0'))
        else:
            assert len(updates)==prior
    statements.append(check('rows.len==0 and data.len==0 and next==0'))
    return function('cursor',statements)

def tests(data, group='all'):
    groups = {}
    for line in data.splitlines():
        row=json.loads(line)
        groups.setdefault(row[0],[]).append(row)
    result=[]
    for family,cases in groups.items():
        if group!='all' and family not in group: continue
        if family=='admit' and group=='all': continue
        if family=='turn':
            result.append(names(cases))
            continue
        for i, (_, *args) in enumerate(cases):
            steps=[]
            if family=='access':
                selector,before,after=args
                steps.append(check(f'apple_accessibility({before})=={after}'))
            elif family=='create':
                a,b,c=args
                steps+=[check(f'apple_links_create(false)=={a}'),check(f'apple_links_create(true)=={b}'),
                        check(f'apple_links_transfer(present: false, flags: 0)=={c}'),
                        check(f'apple_links_transfer(present: true, flags: {b})=={b}')]
            elif family=='grid':
                bits,valid=args
                steps.append(check(f'apple_links_grid({bits})=={bits if valid else 0}'))
            elif family=='select':
                action,before,mac,after=args
                steps.append(check(f'apple_links_select(flags: {before}, action: {action}, preferences: {flag(mac)})=={after}'))
            elif family=='name':
                index,name,presenter=args
                steps += [f'var dst: FixedArray[u8, {len(name)}]=fixed_new()',
                          check(f'apple_link_name(index: {index}, edit dst: dst.as_mut_slice())=={len(name)}'),
                          check(f'dst.as_slice().eq_at(0,{octets(name)})'),
                          check(f'apple_link_presenter({index})=={flag(presenter)}')]
            elif family=='rows':
                fields,rows=args
                steps += array('required',fields)+['var dst: FixedArray[u8, 13]=fixed_new()',
                    check(f'at_selection_required_rows(required: required.as_slice(), edit rows: dst.as_mut_slice())=={len(rows)}')]
                for j,n in enumerate(rows):
                    steps.append(check(f'dst[{j}]=={n}'))
            elif family=='header':
                steps.append(check('apple_revision_header(true)==1'))
            elif family=='revision':
                index,last,valid,count=args
                steps.append(check(f'apple_revision_rows(array: {index}, last: {last})=={index+3 if valid else 0}'))
            elif family=='origin':
                flags,kind,fetch,mut,name,router,count,account,asked,error=args
                call=f'apple_links_origin(flags: {flags}, lists: apple_links_node({kind}), fetches: {fetch}, mutations: {mut}, foreign: apple_links_foreign({octets(name)}), router: {flag(router)}, resources: {count}, answer: '
                steps+=[f'let first={call}0)',check(f'(first==16)=={flag(asked)}')]
                if asked:
                    steps.append(f'let status={call}{1+account})')
                else:
                    steps.append('let status=first')
                steps+=diagnostic(error)
            elif family=='seek':
                flags,p,text,pool,error=args
                steps += [check(f'apple_links_session({flags})')]+array('p',p)+[
                    f'let status=apple_links_seek(p: p.as_slice(), text: {octets(text)}, pool: {octets(pool)})']
                steps+=diagnostic(error)
            elif family=='admit':
                raw,low,high,status,reason=args
                steps += [f'var scratch: FixedArray[u32, {max(1,len(raw))}]=fixed_new()',
                          'var words: FixedArray[u64, 10]=fixed_new()',
                          check(f'apple_admit(data: {octets(raw)}, low: {low}, high: {high}, edit scratch: scratch.as_mut_slice(), edit result: words.as_mut_slice())=={status}')]
            elif family=='skip':
                flags,ok=args
                steps.append(check(f'apple_links_session({flags})=={flag(not ok)}'))
            else: raise ValueError(family)
            result.append(function(family+'_'+str(i), steps))
    return '\n'.join(result)

def diagnostic(error):
    if error is None: return [check('status==0')]
    n=len(error.encode())
    return [f'var dst: FixedArray[u8, {n}]=fixed_new()',
            check(f'apple_links_diagnostic(code: status, edit dst: dst.as_mut_slice())=={n}'),
            check(f'dst.as_slice().eq_at(0,{octets(error)})')]

def source(data):
    return '\n'.join([join.shared(),join.portable(),join.read('identifiers'),
                       tests(data),join.read('oracle/private')])
