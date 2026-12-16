"""Rebuild private entry vectors against the pinned crate and its Cargo artifacts."""
import json
import os
import shutil
from pathlib import Path

def harvest(run, tmp, save):
    root=Path(os.environ["RUST_TREE"])
    src=root/"web/src"
    for filename, func, name in [("modules","runtime","runtime_body"),("modules/local","shape","shape"),("world","zero_value","zero"),("world","surface_decode","decode"),("list_maximum","limit","limit"),("preview","url_origin","origin"),("resource","quote","quote"),("routes","select_template","select"),("modules","grant_lines","grant_lines")]:
        text=(src/(filename+".rs")).read_text()
        start=text.index("fn "+func+"(")
        start=text.rfind("\n",0,start)+1
        (tmp/(name+".rs")).write_text(text[start:text.index("\n}",start)+2])
    preview=(src/"preview.rs").read_text()
    policy=preview[preview.index("fn declared_origins("):preview.index("fn frame_origin(")]
    head=preview[preview.index("    pub fn document_head("):]
    modules=(src/"modules.rs").read_text()
    walk=modules[modules.index("fn bundle_app_web_dir("):modules.index("\n}",modules.index("fn bundle_app_web_dir("))+2]
    # Record insertion order instead of the map; the walk itself is unchanged.
    (tmp/"walk_dir.rs").write_text(walk.replace("BTreeMap<String, Vec<u8>>","Ordered"))
    start=preview.index("pub fn managed(")
    (tmp/"original_managed.rs").write_text(preview[start:preview.index("\n}\n",start)+3])
    (tmp/"original_frame.rs").write_text(preview[preview.index("fn frame_origin("):preview.index("impl Previews {")])
    (tmp/"frames.rs").write_text("use std::collections::BTreeSet;\n"+policy+"struct Previews { origins:BTreeSet<String>, live:bool }\nimpl Previews {\n"+head)
    shutil.copy(src/"world_message.rs",tmp/"message.rs")
    for script in ("world","preview","modules","world-mount","world-send"):
        shutil.copy(src/(script+".js"),tmp)
    shutil.copy("oracle/runtime.rs",tmp)
    shutil.copy("oracle/harvest.rs",tmp)
    log=run("cargo","test","--manifest-path",root/"Cargo.toml","--offline","--locked","-p","exact-static-web","--test","pinned_modules","--test","products","--lib","--no-run","--message-format=json")
    crates={}
    paths=set()
    for item in map(json.loads,log.splitlines()):
        if item["reason"]!="compiler-artifact": continue
        for filename in item["filenames"]:
            p=Path(filename)
            if p.suffix not in (".rlib",".so",".dylib"): continue
            paths.add(p.parent)
            name=item["target"]["name"]
            if name=="sha2" and "sha2@0.10." not in item["package_id"]: continue
            crates[name]=p
    libs=[]
    for dep in ("exact_static_web","exact_plan","url","serde_json","base64","serde","sha2","idna_adapter"):
        libs.extend(["--extern",dep+"="+str(crates[dep])])
    for path in sorted(paths):
        libs.extend(["-L","dependency="+str(path)])
    (tmp/"oracle-libs.json").write_text(json.dumps(libs))
    run("rustc","--edition=2021",tmp/"harvest.rs",*libs,"-o",tmp/"harvest")
    result=run(tmp/"harvest")
    committed=Path("oracle/vectors.jsonl")
    if save: committed.write_text(result)
    assert result==committed.read_text(),"oracle vectors changed"

def literal(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in s)+'"'

def array(name,values):
    yield f'\tvar {name}: FixedArray[u32, {max(len(values),1)}]=fixed_new()'
    for i,x in enumerate(values):
        if x: yield f'\t{name}[{i}]={x}'

def message_case(names, layout, lengths):
    def head(name):
        yield 'fn '+name+'(argc: u32, surface, topic, value, id, request, doc, expected: Slice[u8], ok: bool) -> bool:\n\tfacets fuel'
        yield from array('types',layout['types'])
        yield from array('fields',[t for n,t in layout['fields']])
        yield from array('ends',[sum(lengths[:i+1]) for i in range(len(lengths))])
        yield '\tvar buf: FixedArray[u8, 1024]=fixed_new()\n\tvar why: FixedArray[u8, 512]=fixed_new()\n\tvar scratch: FixedArray[u8, 128]=fixed_new()'
    prefix='web_world_send(argc:, surface:, topic:, value:, id:, request:, doc:, types: types.as_slice(), fields: fields.as_slice(), names: '+literal(names)+', ends: ends.as_slice(), '
    yield from head('web_modules_message_case')
    call=prefix+'edit scratch: scratch.as_mut_slice(), edit why: why.as_mut_slice(), edit dst: buf.as_mut_slice())'
    yield '\tlet result='+call
    yield '\tif ok: return result==as_i64(expected.len) and buf.as_slice().eq_at(0,expected)'
    yield '\treturn result== -10-as_i64(expected.len) and why.as_slice().eq_at(0,expected)\n'
    yield from head('web_modules_message_sizes')
    yield '\tlet full='+call
    yield '\tif ok and (full!=as_i64(expected.len) or not buf.as_slice().eq_at(0,expected)): return false'
    yield '\tif not ok and (full!= -10-as_i64(expected.len) or not why.as_slice().eq_at(0,expected)): return false'
    # Below the first size that answers, every buffer must ask for more
    # space. A refusal needs exactly its Rust diagnostic. A list that
    # collapses to its element is written before it is rewound.
    call=prefix+'edit scratch: scratch.as_mut_slice().take_mut(s), edit why: why.as_mut_slice().take_mut(w), edit dst: buf.as_mut_slice().take_mut(b))'
    yield '\tfor which in 0..<3:\n\t\tvar size: u32=0\n\t\twhile true:'
    yield '\t\t\tvar b: u32=1024\n\t\t\tvar w: u32=512\n\t\t\tvar s: u32=128'
    yield '\t\t\tif which==0: b=size\n\t\t\tif which==1: w=size\n\t\t\tif which==2: s=size'
    yield '\t\t\tlet r='+call
    yield '\t\t\tif r!= -1:'
    yield '\t\t\t\tif r!=full: return false'
    yield '\t\t\t\tif ok and (not buf.as_slice().eq_at(0,expected) or (which==0 and size<expected.len)): return false'
    yield '\t\t\t\tif not ok and (not why.as_slice().eq_at(0,expected) or (which==1 and size!=expected.len)): return false'
    yield '\t\t\t\tbreak'
    yield '\t\t\tsize+=1'
    yield '\t\t\tif (which==0 and size>1024) or (which==1 and size>512) or (which==2 and size>128): return false'
    yield '\treturn true\n'

def sizes(name,call,answer,setup=''):
    """A separate test: every shorter dst asks for more space, the exact one answers."""
    n=len(answer.encode())
    # The body of the enclosing test is still open; finish it first.
    yield f'\tvar buf: FixedArray[u8, {n}]=fixed_new()'
    yield '\tlet n='+call+'edit dst: buf.as_mut_slice())'
    yield f'\treturn n=={n} and buf.as_slice().eq_at(0,{literal(answer)})\n'
    yield f'pub fn {name}() -> bool:\n\tfacets fuel'
    if setup: yield setup
    yield f'\tvar buf: FixedArray[u8, {n}]=fixed_new()'
    yield f'\tfor size in 0..<{n}:'
    yield '\t\tif '+call+f'edit dst: buf.as_mut_slice().take_mut(size))!= -1: return false'
    yield '\tlet n='+call+'edit dst: buf.as_mut_slice())'
    yield f'\treturn n=={n} and buf.as_slice().eq_at(0,{literal(answer)})\n'

def admit_codes():
    """The adapter's own table from K results to Rust's messages."""
    import re
    text=Path('oracle/adapter/frame.rs').read_text()
    return {json.loads(m[2]):int(m[1]) for m in re.finditer(r'(-\d+)=>Err\(("(?:[^"\\]|\\.)*")\)',text)}

def admit(r):
    codes=admit_codes()
    answer=r['answer']
    tag=0 if r['sandbox'] is None else 1
    sandbox=r['sandbox'] or ''
    yield from array('declared_ends',[9,25] if r['declared'] else [])
    handlers=r['handlers']
    yield f'\tvar handlers: FixedArray[u8, {max(1,len(handlers))}]=fixed_new()'
    for j,h in enumerate(handlers):
        if h: yield f'\thandlers[{j}]={h}'
    yield '\tvar buf: FixedArray[u8, 64]=fixed_new()'
    call=(f'web_preview_admit(standalone: {int(r["standalone"])}, partition: {int(r["partition"])}, kind: {r["kind"]}, policy: {tag}, '
          f'sandbox: {literal(sandbox)}, handlers: handlers.as_slice().take({len(handlers)}), src: {literal(r["src"] if r["kind"]==2 else "")}, '
          f'declared: {literal("https://ahttp://localhost" if r["declared"] else "")}, ends: declared_ends.as_slice().take({2 if r["declared"] else 0}), edit dst: buf.as_mut_slice())')
    yield '\tlet n='+call
    if isinstance(answer,str) and answer in codes:
        yield f'\treturn n== {codes[answer]}\n'
    elif answer==0:
        yield '\treturn n==0\n'
    else:
        yield f'\treturn n=={len(answer.encode())} and buf.as_slice().eq_at(0,{literal(answer)})\n'

def walk(r):
    nodes=r['nodes']
    def ends(key):
        total=0
        out=[]
        for n in nodes:
            total+=len(n[key].encode())
            out.append(total)
        return out
    starts=[]
    kids=[]
    for n in nodes:
        starts.append(len(kids))
        kids.extend(n['kids'])
    yield from array('name_ends',ends('name'))
    yield from array('canon_ends',ends('canon'))
    yield from array('kinds',[n['kind'] for n in nodes])
    yield from array('sizes',[n['size'] for n in nodes])
    yield from array('kid_start',starts)
    yield from array('kid_count',[len(n['kids']) for n in nodes])
    yield from array('kids',kids)
    answer=r['answer']
    text=''.join(a+'\n' for a in answer) if isinstance(answer,list) else ''
    # A refused walk may publish earlier files first.
    yield f'\tvar listing: FixedArray[u8, {len(text.encode()) if text else 1024}]=fixed_new()'
    yield (f'\tlet n=web_modules_walk_drive(names: {literal("".join(n["name"] for n in nodes))}, name_ends: name_ends.as_slice(), '
           f'canons: {literal("".join(n["canon"] for n in nodes))}, canon_ends: canon_ends.as_slice(), kinds: kinds.as_slice(), sizes: sizes.as_slice(), '
           f'kid_start: kid_start.as_slice(), kid_count: kid_count.as_slice(), kids: kids.as_slice().take({len(kids)}), edit listing: listing.as_mut_slice())')
    if isinstance(answer,list):
        yield f'\treturn n=={len(text.encode())} and listing.as_slice().eq_at(0,{literal(text)})\n'
    else:
        yield f'\treturn n== {answer}\n'

def cases():
    for i,line in enumerate(Path("oracle/vectors.jsonl").read_text().rstrip("\n").split("\n")):
        r=json.loads(line)
        op=r['op']
        if op=='types':
            layout=r
            names=''.join(n for n,t in r['fields'])
            lengths=[len(n.encode()) for n,t in r['fields']]
            yield from message_case(names, layout, lengths)
            continue
        yield f'pub fn test_web_modules_{op}_{i}() -> bool:\n\tfacets fuel'
        answer=r['answer']
        if op=='send':
            args=r['args']
            values=', '.join(k+': '+literal(x) for k,x in zip(('surface','topic','value','id','request'),args+['']*5))
            yield f'\treturn web_modules_message_case(argc: {len(args)}, {values}, doc: {literal(r["doc"])}, expected: {literal(answer)}, ok: {str(r["ok"]).lower()})\n'
            # A separate test per vector keeps every earlier test body intact.
            yield f'pub fn test_web_modules_send_sizes_{i}() -> bool:\n\tfacets fuel'
            yield f'\treturn web_modules_message_sizes(argc: {len(args)}, {values}, doc: {literal(r["doc"])}, expected: {literal(answer)}, ok: {str(r["ok"]).lower()})\n'
            continue
        if op in ('schema','surface'):
            yield from array('types',layout['types'])
            yield from array('fields',[t for n,t in layout['fields']])
            yield from array('ends',[sum(lengths[:j+1]) for j in range(len(lengths))])
            rows=f'types: types.as_slice(), fields: fields.as_slice(), names: {literal(names)}, ends: ends.as_slice(), '
            if op=='schema':
                yield from array('params',r['params'])
                call=f'web_modules_local_schema(params: params.as_slice().take({len(r["params"])}), '+rows
                if answer is None:
                    yield '\tvar buf: FixedArray[u8, 128]=fixed_new()'
                    yield '\treturn '+call+'edit dst: buf.as_mut_slice())== '+('-6' if r['params']==[10] else '-7')+'\n'
                    continue
            else:
                yield '\tvar path: FixedArray[u8, 64]=fixed_new()\n\tvar flags: FixedArray[u8, 1]=fixed_new()'
                call=f'web_world_resource_row(named: 1, present: 1, metrics: 0, valid: 1, name: b"world", resource: b"hud", root: {r["id"]}, '+rows+'edit path: path.as_mut_slice(), edit flags: flags.as_mut_slice(), '
        if op=='policy':
            entries=r['entries']
            yield from array('ends',[len(''.join(entries[:j+1]).encode()) for j in range(len(entries))])
            yield '\tvar scratch: FixedArray[u8, 128]=fixed_new()'
            yield f'\treturn web_preview_policy(form: {r["form"]}, declared: {literal("".join(entries))}, ends: ends.as_slice().take({len(entries)}), edit scratch: scratch.as_mut_slice())== {answer}\n'
            continue
        if op=='head':
            entries=r['entries']
            yield from array('ends',[len(''.join(entries[:j+1]).encode()) for j in range(len(entries))])
            yield f'\tvar order: FixedArray[u32, {max(1,len(entries))}]=fixed_new()'
            call=f'web_preview_document_head(data: {literal("".join(entries))}, ends: ends.as_slice().take({len(entries)}), literals: {r["literals"]}, bound: {int(r["bound"])}, live: {int(r["live"])}, edit order: order.as_mut_slice(), '
            if not answer:
                yield '\tvar buf: FixedArray[u8, 1]=fixed_new()'
                yield '\treturn '+call+'edit dst: buf.as_mut_slice())==0\n'
                continue
            yield from sizes(f'test_web_modules_head_sizes_{i}',call,answer,'\tvar order: FixedArray[u32, '+str(max(1,len(entries)))+']=fixed_new()\n'+'\n'.join(array('ends',[len(''.join(entries[:j+1]).encode()) for j in range(len(entries))])))
            continue
        if op=='origin':
            call=f'web_preview_origin(source: {literal(r["source"])}, '
            if answer is None:
                yield '\tvar buf: FixedArray[u8, 256]=fixed_new()'
                yield '\treturn '+call+'edit dst: buf.as_mut_slice())== -5\n'
                continue
            yield from sizes(f'test_web_modules_origin_sizes_{i}',call,answer)
            continue
        if op=='admit':
            yield from admit(r)
            continue
        if op=='walk':
            yield from walk(r)
            continue
        if op=='grants':
            def table(name,items):
                yield from array(name,[len(''.join(items[:j+1]).encode()) for j in range(len(items))])
            yield from table('ends',r['lines'])
            yield from table('ids',r['ids'])
            yield from table('allowed',r['local'])
            yield '\tvar meta: FixedArray[u8, 2]=fixed_new()'
            yield f'\tvar dst: FixedArray[u8, {max(1,len(answer.encode()))}]=fixed_new()'
            yield (f'\tlet n=web_modules_grants(lines: {literal("".join(r["lines"]))}, ends: ends.as_slice().take({len(r["lines"])}), loaders: {literal("".join(r["ids"]))}, '
                   f'ids: ids.as_slice().take({len(r["ids"])}), local: {literal("".join(r["local"]))}, allowed: allowed.as_slice().take({len(r["local"])}), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())')
            yield f'\treturn n=={len(answer.encode())} and dst.as_slice().eq_at(0,{literal(answer)}) and meta[0]=={int(r["clipboard"])} and meta[1]=={int(r["local_runtime"])}\n'
            continue
        if op=='exports':
            def table(name,items):
                yield from array(name,[len(''.join(items[:j+1]).encode()) for j in range(len(items))])
            yield from table('ends',r['exports'])
            yield from table('req',r['required'])
            yield (f'\treturn web_modules_local_exports(outputs: {r["outputs"]}, roster: {int(r["views"])}, exports: {literal("".join(r["exports"]))}, ends: ends.as_slice().take({len(r["exports"])}), '
                   f'required: {literal("".join(r["required"]))}, req: req.as_slice().take({len(r["required"])}), imports: {r["imports"]})== {answer}\n')
            continue
        if op=='bundle':
            body=r['bytes'].encode()
            yield f'\tvar asset: FixedArray[u8, {len(body)}]=fixed_new()\n\tvar written: FixedArray[u32, 1]=fixed_new()'
            yield f'\tvar dst: FixedArray[u8, {len(answer.encode())}]=fixed_new()'
            yield f'\tif web_modules_local_bundle(slug: {literal(r["slug"])}, code: {literal(r["code"])}, api: {literal(r["api"])}, edit asset: asset.as_mut_slice().take_mut({len(body)-1}), edit written: written.as_mut_slice(), edit dst: dst.as_mut_slice())!= -1: return false'
            yield f'\tlet n=web_modules_local_bundle(slug: {literal(r["slug"])}, code: {literal(r["code"])}, api: {literal(r["api"])}, edit asset: asset.as_mut_slice(), edit written: written.as_mut_slice(), edit dst: dst.as_mut_slice())'
            yield f'\treturn n=={len(answer.encode())} and dst.as_slice().eq_at(0,{literal(answer)}) and written[0]=={len(body)} and asset.as_slice().eq_at(0,{literal(body)})\n'
            continue
        if op=='row':
            call=f'web_modules_local_resource_row(initial: {literal(r["initial"])}, gate: {literal(r["gate"])}, call: {literal(r["call"])}, decode: {literal(r["decode"])}, name: {literal(r["name"])}, '
        if op=='handler':
            call=f'web_modules_local_handler(present: {int(r["present"])}, press: {literal(r["press"])}, name: {literal(r["name"])}, schema: {literal(r["schema"])}, '
        if op=='managed':
            yield f'\treturn web_preview_managed(webview: {r["webview"]}, handlers: {r["handlers"]}, literal: {int(r["literal"])}, sandbox: {literal(r["sandbox"])})=={str(answer).lower()}\n'
            continue
        if op=='runtime':
            parts=[s for pair in sorted(r['loaders'].items()) for s in pair]
            yield from array('offsets',[len(''.join(parts[:j+1]).encode()) for j in range(len(parts))])
            call=f'web_modules_runtime(routes: {int(r["routed"])}, embed: 0, fragment: 0, has_views: {int(r["views"]!="{}")}, loaders: {literal("".join(parts))}, ends: offsets.as_slice(), configs: {literal(r["configs"])}, views: {literal(r["views"])}, grants: {literal(r["grants"])}, '
        if op=='mount':
            args=', '.join(f'{k}: {str(bool(r["mask"]&(1<<j))).lower()}' for j,k in enumerate(('metrics','scale','shortcuts','late','frames','send')))
            call=f'web_modules_mount({args}, '
        if op=='host': call=f'web_modules_host(has_local: {int(r["local"])}, '
        if op=='asset': call='web_preview_asset('
        if op=='world':
            yield '\tvar empty: FixedArray[u32, 1]=fixed_new()'
            call=f'web_world_runtime(enabled: 1, metrics: 0, scale: 0, shortcuts: 0, development: 0, sending: 0, cursor: {int(r["cursor"])}, bundles: b"", ends: empty.as_slice().take(0), '
        if op=='worlds':
            parts=[s for pair in r['bundles'].items() for s in pair]
            yield from array('offsets',[len(''.join(parts[:j+1]).encode()) for j in range(len(parts))])
            m=r['mask']
            flags=', '.join(f'{k}: {int(bool(m&(1<<b)))}' for k,b in (('metrics',0),('scale',1),('shortcuts',2),('development',4),('sending',5)))
            call=f'web_world_runtime(enabled: 1, {flags}, cursor: {int(r["cursor"])}, bundles: {literal("".join(parts))}, ends: offsets.as_slice(), '
        if op=='digest':
            f=r['files']
            keys=['embed.mjs','chunks/game.mjs','bridge.json']
            data=b''.join(bytes(f[k]) for k in keys)
            yield from array('ends',[sum(map(len,keys[:j+1])) for j in range(3)])
            yield from array('offsets',[sum(len(f[k]) for k in keys[:j+1]) for j in range(3)])
            yield '\tvar order: FixedArray[u32, 3]=fixed_new()\n\tvar bounds: FixedArray[u32, 4]=fixed_new()'
            call=f'web_world_bundle_emit(dir: b"preview", manifest: {literal(f["bridge.json"])}, names: {literal("".join(keys))}, ends: ends.as_slice(), contents: {literal(data)}, offsets: offsets.as_slice(), status: b"\\x00\\x00\\x00", late: 0, edit order: order.as_mut_slice(), edit bounds: bounds.as_mut_slice(), '
            answer='/worlds/'+answer+'/embed.mjs'
        n=len(answer.encode())
        if n>3000:
            yield f'\tvar buf: Arena[u8]=arena_new(0)\n\tfor i in 0..<{n}:\n\t\tif not buf.push(0): return false'
        else:
            yield f'\tvar buf: FixedArray[u8, {n}]=fixed_new()'
        yield '\tlet n='+call+'edit dst: buf.as_mut_slice())'
        if op=='surface':
            yield f'\tif flags[0]!={int(r["bounded"])}: return false'
        if op=='digest':
            yield '\tif bounds[3]!=3 or order[0]!=2 or order[1]!=1 or order[2]!=0: return false'
        yield f'\treturn n=={n} and buf.as_slice().eq_at(0,{literal(answer)})\n'

SIZED=('origin','head','send','admit')

def replay():
    """The fixed vectors, then a size test for each answer written to dst.

    Size tests are separate items, so every earlier test body stays intact.
    Below the answer's length each dst must ask for more space. Answers over
    4096 bytes check every size in their first and last 512 bytes and every
    61st size between, to keep Pilot runs bounded.
    """
    import re
    text='\n'.join(cases())
    yield text
    for item in re.split(r'(?m)^(?=pub fn test_web_modules_)',text):
        m=re.match(r'pub fn test_web_modules_([a-z]+)_(\d+)\(\)',item)
        if not m or m[1] in SIZED: continue
        lines=item.rstrip('\n').split('\n')
        calls=[l for l in lines if l.startswith('\tlet n=') and l.endswith('edit dst: buf.as_mut_slice())')]
        last=re.match(r'\treturn n==(\d+) and buf\.as_slice\(\)\.eq_at\(0,(.*)\)$',lines[-1])
        if len(calls)!=1 or not last: continue
        n=int(last[1])
        call=calls[0][len('\tlet n='):-len('edit dst: buf.as_mut_slice())')]
        setup=lines[1:lines.index(calls[0])]
        yield f'pub fn test_web_modules_{m[1]}_sizes_{m[2]}() -> bool:\n\tfacets fuel'
        yield '\n'.join(setup)
        yield f'\tvar size: u32=0\n\twhile size<{n}:'
        yield '\t\tif '+call+'edit dst: buf.as_mut_slice().take_mut(size))!= -1: return false'
        if n>4096: yield f'\t\tif size>=512 and size+512<{n}: size+=60'
        yield '\t\tsize+=1'
        yield calls[0]
        yield lines[-1]+'\n'
