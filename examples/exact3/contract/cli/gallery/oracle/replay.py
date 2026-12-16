"""Group equal syntax loans so each K replay creates its tree once."""
import json
from collections import defaultdict


def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'


def words(name,values):
    n=len(values)
    if max(values,default=0)<256:
        raw=literal(values)
        read=f'as_u32({name}_raw[i])'
    else:
        raw=literal(b''.join(x.to_bytes(4,'little') for x in values))
        read=f'{name}_raw.read_u32_le(i*4)'
    return [f'var {name}: FixedArray[u32, {max(n,1)}]=fixed_new()',
            f'let {name}_raw={raw}', f'for i in 0..<{n}:',
            f'\t{name}[i]={read}']


def test(name,lines):
    return '\npub fn test_cli_'+name+'() -> bool:\n\tfacets no_gc, fuel\n\t'+'\n\t'.join(lines+['return true'])+'\n'


def inert(transcript,module):
    trees=defaultdict(list)
    for line in transcript.splitlines():
        c,p,tree,offsets,text,answers=line.split('\t')
        trees[(tree,offsets,text)].append((c,p,json.loads(answers)))
    if module=='inert':
        program='from "inert.lsrk" import cli_inert_sinks, cli_inert_compared\n'
    else:
        program='from "handler.lsrk" import cli_inert_handler\n'
    for i,(key,rows) in enumerate(trees.items()):
        tree,offsets,text=map(json.loads,key)
        lines=words('tree',tree)
        if module=='handler':
            lines+=words('offsets',offsets)+['let text='+literal(text)]
        lines+=[f'var buf: FixedArray[u32, {len(tree)+2}]=fixed_new()']
        for c,p,(flags,eq,ne,sig) in rows:
            args=f'component: {c}, prop: {p}'
            if module=='inert':
                lines+=[f'if cli_inert_sinks(tree: tree.as_slice(), {args}, edit queue: buf.as_mut_slice())!={flags[0]}: return false']
                for b,keys in [('false',eq),('true',ne)]:
                    call=f'cli_inert_compared(tree: tree.as_slice(), {args}, ne: {b}, edit dst: buf.as_mut_slice()'
                    lines+=[f'if {call})!={len(keys)}: return false']
                    lines += [f'if buf[{j}]!={k}: return false' for j,k in enumerate(keys)]
                    if keys:
                        lines+=[f'if {call}.take_mut({len(keys)-1}))!=-1: return false']
            else:
                call=f'cli_inert_handler(tree: tree.as_slice(), offsets: offsets.as_slice(), text:, {args}, edit signature: buf.as_mut_slice()'
                lines+=[f'if {call})!={len(sig)}: return false']
                lines += [f'if buf[{j}]!={v}: return false' for j,v in enumerate(sig)]
                if sig:
                    lines+=[f'if {call}.take_mut({len(sig)-1}))!=-1: return false']
        if module=='inert':
            lines += ['if cli_inert_sinks(tree: tree.as_slice(), component: 0, prop: 0, edit queue: buf.as_mut_slice().take_mut(1))!=-1: return false']
        program+=test(module+'_'+str(i),lines)
    return program


def actions(rows):
    program='from "actions.lsrk" import cli_inert_role, cli_inert_new, cli_inert_action, cli_inert_stem, cli_inert_declarations\n'
    checks=[]
    for i,row in enumerate(rows.splitlines()):
        kind,*parts=row.split('\t')
        if kind=='R':
            name,k=parts
            checks.append(f'if cli_inert_role({literal(name.encode())})!={k}: return false')
            continue
        signatures,labels,decls=map(json.loads,parts)
        starts=[0]
        data=[]
        for s in signatures:
            data+=s
            starts.append(len(data))
        lines=words('starts',starts)+words('data',data)
        lines+=[f'var order: FixedArray[u32, {len(starts)}]=fixed_new()',
                'var dst: FixedArray[u8, 512]=fixed_new()']
        ds=decls.splitlines(keepends=True)
        call=f'cli_inert_new(data: data.as_slice().take({len(data)}), starts: starts.as_slice(), edit order: order.as_mut_slice()'
        lines+=[f'if {call})!={len(ds)}: return false']
        for j,d in enumerate(ds):
            name=d.split('(')[0].split()[-1]
            at=labels.index(name)
            lines+=[f'if order[{j}]!={at}: return false']
            sig=f'data.as_slice().tail({starts[at]}).take({len(signatures[at])})'
            for fn,expected in [('cli_inert_stem(',name.removesuffix('_3')),
                                (f'cli_inert_declarations(name: b"{name}", ',d)]:
                value=expected.encode()
                expr=fn+f'signature: {sig}, edit dst: dst.as_mut_slice()'
                lines+=[f'if {expr}.take_mut({len(value)}))!={len(value)}: return false',
                        f'if not dst.as_slice().eq_at(0,{literal(value)}): return false',
                        f'if {expr}.take_mut({len(value)-1}))!=-1: return false']
        for j,s in enumerate(signatures):
            if not s and j!=0: continue
            index=signatures.index(s) if s else 4294967295
            lines+=[f'if cli_inert_action(data: data.as_slice(), starts: starts.as_slice(), signature: data.as_slice().tail({starts[j]}).take({len(s)}))!={index}: return false']
        if ds: lines+=[f'if {call}.take_mut({len(ds)-1}))!=-1: return false']
        program+=test('actions_'+str(i),lines)
    return program+test('roles',checks)


def previews(rows):
    program='from "previews.lsrk" import cli_preview_default, cli_preview_option, cli_preview_message, cli_preview_match\n'
    keys=['','width','height','scheme','text-scale','reduced-motion','now']
    lines=['var state: FixedArray[u64, 6]=fixed_new()','var dst: FixedArray[u8, 256]=fixed_new()']
    msgs=set()
    filters=[]
    for i,line in enumerate(rows.splitlines()):
        if line.startswith('F\t'):
            _,name,pat,want=line.split('\t')
            filters+=[f'if cli_preview_match(name: {literal(name.encode())}, filter: {literal(pat.encode())})!={want}: return false']
            continue
        inputs,state=map(json.loads,line.split('\t'))
        checks=['if not cli_preview_default(edit state: state.as_mut_slice()): return false']
        for key,kind,bits,text,msg in inputs:
            tag=0 if not msg else keys.index(key) if key in keys[1:] else 7
            name=literal(key.encode())
            checks+=[f'if cli_preview_option(name: {name}, kind: {kind}, bits: {bits}, text: {literal(text.encode())}, edit state: state.as_mut_slice())!={tag}: return false']
            if msg and msg not in msgs:
                msgs.add(msg)
                n=len(msg.encode())
                call=f'cli_preview_message(key: {tag}, name: {name}, edit dst: dst.as_mut_slice()'
                checks+=[f'if {call}.take_mut({n}))!={n}: return false',
                         f'if not dst.as_slice().eq_at(0,{literal(msg.encode())}): return false',
                         f'if {call}.take_mut({n-1}))!=-1: return false']
        checks.append('if '+' or '.join(f'state[{j}]!={v}' for j,v in enumerate(state))+': return false')
        program+=test('preview_'+str(i),lines+checks)
    filters+=['if cli_preview_default(edit state: state.as_mut_slice().take_mut(5)): return false',
              'if cli_preview_option(name: b"x", kind: 0, bits: 0, text: b"", edit state: state.as_mut_slice().take_mut(5))!=8: return false',
              'if cli_preview_option(name: b"\\xff", kind: 0, bits: 0, text: b"", edit state: state.as_mut_slice())!=9: return false',
              'if cli_preview_option(name: b"a", kind: 0, bits: 0, text: b"\\xff", edit state: state.as_mut_slice())!=9: return false',
              'if cli_preview_option(name: b"reduced-motion", kind: 2, bits: 2, text: b"", edit state: state.as_mut_slice())!=5: return false',
              'if cli_preview_message(key: 0, name: b"", edit dst: dst.as_mut_slice())!=-2: return false',
              'if cli_preview_message(key: 8, name: b"", edit dst: dst.as_mut_slice())!=-2: return false']
    return program+test('preview_filter',lines+filters)


def gallery(rows):
    program='from "gallery.lsrk" import cli_gallery_literal, cli_gallery_line, cli_gallery_unique, cli_gallery_ignored\n'
    for i,line in enumerate(rows.splitlines()):
        k,*vals=line.split('\t')
        s,*args=map(json.loads,vals)
        raw=literal(s)
        lines=[]
        if k=='G':
            lines.append(f'if cli_gallery_ignored({raw})!={vals[-1]}: return false')
        else:
            if k=='L':
                want,n=args
                lines+=[f'if cli_gallery_line({raw})!={n}: return false']
                call=f'cli_gallery_literal(s: {raw}, '
            if k=='U':
                names,ends,want=args
                lines+=words('ends',ends)
                call=f'cli_gallery_unique(want: {raw}, names: {literal(names)}, ends: ends.as_slice().take({len(ends)}), '
            n=len(want)
            call+='edit dst: dst.as_mut_slice()'
            lines+=[f'var dst: FixedArray[u8, {n}]=fixed_new()',
                    f'if {call}.take_mut({n-1}))!=-1: return false',
                    f'if {call})!={n}: return false',
                    f'if not dst.as_slice().eq_at(0,{literal(want)}): return false']
        program+=test('gallery_'+str(i),lines)
    return program+test('gallery_malformed',[
        'var ends: FixedArray[u32, 1]=fixed_new()',
        'var dst: FixedArray[u8, 8]=fixed_new()',
        'if cli_gallery_literal(s: b"", edit dst: dst.as_mut_slice().take_mut(0))!=-1: return false',
        'if cli_gallery_unique(want: b"", names: b"", ends: ends.as_slice().take(0), edit dst: dst.as_mut_slice().take_mut(0))!=0: return false',
        'if cli_gallery_literal(s: b"\\xff", edit dst: dst.as_mut_slice())!=-2: return false',
        'if cli_gallery_unique(want: b"\\xff", names: b"", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=-2: return false',
        'if cli_gallery_unique(want: b"k", names: b"k", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=-2: return false',
        'ends[0]=1',
        'if cli_gallery_unique(want: b"k", names: b"\\xff", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=-2: return false',
        'if cli_gallery_unique(want: b"k", names: b"", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=-2: return false'])


def inspection(rows):
    program='from "inspection.lsrk" import cli_preview_inspect, cli_preview_round\n'
    numbers=[]
    for i,line in enumerate(rows.splitlines()):
        k,*items=line.split('\t')
        if k=='N':
            numbers.append(f'if cli_preview_round({items[0]})!={items[1]}: return false')
            continue
        data,text,width,state,dst=map(json.loads,items)
        lines=words('data',data)
        lines+=[f'var state: FixedArray[u32, {max(len(state),1)}]=fixed_new()',
                f'var dst: FixedArray[u8, {len(text)+len(dst)+16}]=fixed_new()']
        call=f'cli_preview_inspect(rows: data.as_slice().take({len(data)}), text: {literal(text)}, viewport: {width}, edit state: state.as_mut_slice()'
        if state:
            lines+=[f'if {call}.take_mut({len(state)-1}), edit dst: dst.as_mut_slice())!=-1: return false']
        if dst:
            lines+=[f'if {call}, edit dst: dst.as_mut_slice().take_mut({len(dst)-1}))!=-1: return false']
        lines+=[f'if {call}, edit dst: dst.as_mut_slice())!={len(dst)}: return false']
        lines+=[f'if state[{j}]!={v}: return false' for j,v in enumerate(state)]
        if dst:
            lines+=[f'if not dst.as_slice().eq_at(0,{literal(dst)}): return false']
        program+=test('inspection_'+str(i),lines)
    # Empty run at exact capacity. A whitespace-only part contributes
    # neither text nor a trailing separator. Fail in the first of two
    # children as well as in the final child.
    missing=[0,4294967295]
    root=[2,2,0]+missing*7+[0]*4
    def run(at,n):
        return [0,1,0]+missing*5+[at,n]+missing+[0]*4
    case=words('rows',root+run(0,1)+run(1,1))
    case+=['var state: FixedArray[u32, 12]=fixed_new()',
           'var dst: FixedArray[u8, 8]=fixed_new()']
    call='cli_preview_inspect(rows: rows.as_slice(), text: b"x ", viewport: 0, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice()'
    case+=[f'if {call}.take_mut(0))!=-1: return false',
           f'if {call})!=2: return false',
           'if state[3]!=1 or dst[0]!=120 or dst[1]!=120: return false',
           'rows[0]=0','rows[1]=1','rows[14]=0','rows[35]=0','rows[56]=0',
           f'if {call}.take_mut(0))!=0: return false']
    program+=test('inspect_exact_empty',case)
    return program+test('round_frame',numbers)+'''
pub fn test_cli_bad_tree() -> bool:
	var data: FixedArray[u32, 21]=fixed_new()
	var state: FixedArray[u32, 4]=fixed_new()
	var dst: FixedArray[u8, 1]=fixed_new()
	if cli_preview_inspect(rows: data.as_slice().take(20), text: b"", viewport: 0, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())!=-2: return false
	data[0]=1
	if cli_preview_inspect(rows: data.as_slice(), text: b"", viewport: 0, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())!=-2: return false
	data[0]=0
	data[4]=1
	if cli_preview_inspect(rows: data.as_slice(), text: b"", viewport: 0, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())!=-2: return false
	if cli_preview_inspect(rows: data.as_slice(), text: b"\\xff", viewport: 0, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())!=-2: return false
	data[3]=2
	return cli_preview_inspect(rows: data.as_slice(), text: b"x", viewport: 0, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())==-2
'''


def generate(rows):
    program='from "generate.lsrk" import cli_generate, cli_gallery_attribution, cli_gallery_first_error\n'
    checks=words('uses',[3,8,10])+words('ranges',[1,8,12,4,14,16])
    init='var state: FixedArray[u64, 4]=fixed_new()'
    lines=[init]
    for i,line in enumerate(rows.splitlines()):
        k,*args=line.split('\t')
        if k=='S':
            bitmap,event,expected=args
            result=int(expected)
            op=result if result<10 else 2
            call=f'cli_generate(refused: {literal(json.loads(bitmap))}, event: {event}, edit state: state.as_mut_slice())'
            lines+=[f'if {call}!={op}: return false']
            if op==2:
                lines+=[f'if state[2]!={result-10}: return false']
        if k=='E':
            program+=test('generate_'+str(i),lines)
            lines=[init]
        if k=='A':
            here,number,want=args
            checks+=[f'if cli_gallery_attribution(here: {here}, line: {number}, uses: uses.as_slice(), ranges: ranges.as_slice())!={want}: return false']
        if k=='W':
            marks,want=args
            checks+=[f'if cli_gallery_first_error({literal(json.loads(marks))})!={want}: return false']
    guards=[init]
    for j,event in [(0,1),(1,0),(1,6),(2,0),(2,3),(3,0),(4,1),(5,0)]:
        guards+=[f'state[0]={j}',f'if cli_generate(refused: b"x", event: {event}, edit state: state.as_mut_slice())!=0: return false']
    guards+=['state[0]=0','if cli_generate(refused: b"", event: 0, edit state: state.as_mut_slice().take_mut(3))!=0: return false',
             'state[1]=3','if cli_generate(refused: b"", event: 0, edit state: state.as_mut_slice())!=0: return false',
             'state[1]=0','state[2]=1','if cli_generate(refused: b"", event: 0, edit state: state.as_mut_slice())!=0: return false',
             'state[0]=2','if cli_generate(refused: b"x", event: 1, edit state: state.as_mut_slice())!=0: return false']
    return program+test('attribution',checks)+test('generation_state',guards)


def placement(rows):
    program='from "placement.lsrk" import cli_gallery_relative, cli_gallery_scope, cli_gallery_overwrite\n'
    for i,row in enumerate(rows.splitlines()):
        a,b,ends,text,repo,code,path=map(json.loads,row.split('\t'))
        lines=words('a',a)+words('b',b)+words('ends',ends)
        x=f'a.as_slice().take({len(a)})'
        y=f'b.as_slice().take({len(b)})'
        z=f'ends.as_slice().take({len(ends)})'
        lines+=[f'if cli_gallery_scope(root: {x}, dest: {y}, repository: {repo})!={code}: return false',
                f'var dst: FixedArray[u8, {max(1,len(path))}]=fixed_new()']
        call=f'cli_gallery_relative(origin: {x}, to: {y}, ends: {z}, text: {literal(text)}, edit dst: dst.as_mut_slice()'
        if path:
            lines+=[f'if {call}.take_mut({len(path)-1}))!=-1: return false']
        lines+=[f'if {call}.take_mut({len(path)}))!={len(path)}: return false']
        if path:
            lines+=[f'if not dst.as_slice().eq_at(0,{literal(path)}): return false']
        program+=test('placement_'+str(i),lines)
    lines=[]
    for ours in ('true','false'):
        for link in ('true','false'):
            want='true' if ours=='true' and link=='false' else 'false'
            lines+=[f'if cli_gallery_overwrite(ours: {ours}, link: {link})!={want}: return false']
    lines+=words('a',[0,1])+words('ends',[1,2])
    lines+=['var dst: FixedArray[u8, 16]=fixed_new()',
            'if cli_gallery_scope(root: a.as_slice().take(1), dest: a.as_slice(), repository: 3)!=3: return false']
    call='cli_gallery_relative(origin: a.as_slice(), to: a.as_slice(), ends: ends.as_slice()'
    tail=', text: b"xy", edit dst: dst.as_mut_slice())!=-2: return false'
    lines+=['if '+call+'.take(1)'+tail]
    for change in ('ends[1]=0','ends[1]=1','ends[1]=3'):
        lines+=[change,'if '+call+tail]
    lines+=['ends[0]=3','ends[1]=2','if '+call+tail,
            'ends[0]=0','if '+call+tail.replace('!=-2','!=0'),
            'if cli_gallery_scope(root: a.as_slice().take(1), dest: a.as_slice(), repository: 2)!=2: return false',
            'a[0]=3',
            'if cli_gallery_scope(root: a.as_slice().tail(1), dest: a.as_slice(), repository: 4294967295)!=2: return false',
            'if cli_gallery_relative(origin: a.as_slice(), to: a.as_slice().take(0), ends: ends.as_slice().take(0), text: b"", edit dst: dst.as_mut_slice().take_mut(2))!=-1: return false']
    return program+test('placement_invalid',lines)
