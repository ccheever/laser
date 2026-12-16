from pathlib import Path
import sys
import re
from collections import Counter

def literal(h):
    if h=="-": h=""
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'

def replay(line):
    op,*row=line.split()
    if op in ('metrics','invalid'):
        w,h=row[:2]
        data=literal(row[2] if op=='metrics' else '010203')
        call=f'gn_metrics(rgba: {data}, width: {w}, height: {h}, edit bits: a.as_mut_slice())'
        yield 'var a: FixedArray[u32, 8]=fixed_new()'
        if op=='invalid':
            yield 'a[0]=123'
            yield f'return {call}==1 and a[0]==123'
        else:
            yield f'if {call}!=0: return false'
            yield 'return '+' and '.join(f'a[{i}]=={x}' for i,x in enumerate(row[3:]))
    elif op in ('png','envelope'):
        size=len(row[-1])//2
        yield f'var dst: FixedArray[u8, {size}]=fixed_new()'
        if op=='png':
            w,h,flip,pix,_=row
            fn=f'gn_held_png(pixels: {literal(pix)}, width: {w}, height: {h}, flipped: {flip}, '
        else:
            fn=f'gn_envelope(save: {literal(row[0])}, prefs: {literal(row[1])}, '
        yield f'if {fn}edit dst: dst.as_mut_slice().take_mut({size-1}))!={size}: return false'
        yield 'if dst[0]!=0: return false'
        yield f'if {fn}edit dst: dst.as_mut_slice())!={size}: return false'
        yield f'return dst.as_slice().eq_at(0, {literal(row[-1])})'
    elif op=='parts':
        yield 'var a: FixedArray[u32, 3]=fixed_new()'
        yield f'if gn_parts(bytes: {literal(row[0])}, edit ends: a.as_mut_slice())!={row[1]}: return false'
        ends=row[2:] or [0,0,0]
        yield 'return '+' and '.join(f'a[{i}]=={x}' for i,x in enumerate(ends))
    elif op=='period':
        yield f'return gn_side_period({row[0]})=={row[1]}'
    elif op=='restart':
        yield f'return gn_metal_restart(have: {row[0]}, elapsed_seconds: {row[1]})=={row[2]}'
    elif op=='nanos':
        yield f'return gn_world_nanos(sec: {row[0]}, sub: {row[1]})=={row[2]}'
    elif op=='deadline':
        yield 'var a: FixedArray[u64, 2]=fixed_new()'
        args=', '.join(f'{k}: {x}' for k,x in zip('have ls ln ns nn ps pn'.split(),row))
        yield f'if not gn_world_deadline({args}, edit dst: a.as_mut_slice()): return false'
        yield f'return a[0]=={row[-2]} and a[1]=={row[-1]}'
    elif op=='writer':
        args=', '.join(f'{k}: {x}' for k,x in zip('seed stop full trace recorded status published left'.split(),row))
        yield f'return gn_writer_case({args})'
    elif op=='errno':
        yield f'return gn_os_error({row[0]})=={row[1]}'
    elif op=='command':
        args=[] if row[0]=='-' else row[0].split('|')
        yield 'var slots: FixedArray[u64, 22]=fixed_new()'
        yield 'var targets: FixedArray[u64, 32]=fixed_new()'
        yield 'var rc: u32=0'
        for i,arg in enumerate(args):
            yield f'if rc==0: rc=gn_command_token(token: {literal(arg.encode().hex())}, index: {i}, debug: true, edit s: slots.as_mut_slice(), edit targets: targets.as_mut_slice())'
        yield 'if rc==0: rc=gn_command_finish(edit s: slots.as_mut_slice())'
        yield f'if rc!={row[1]}: return false'
        for i,v in enumerate(row[2:],1):
            if i==19: continue
            expr=f'slots[{i}]' if i<=20 else f'targets[{i-21}]'
            if i==18: expr=f'({expr}&0xe000)'
            yield f'if {expr}!={v}: return false'
        yield 'return true'
    elif op in ('name','logical','unhex'):
        yield 'var buf: FixedArray[u8, 133]=fixed_new()'
        if op=='name':
            name,file,valid=row
            n=len(file)//2 if valid=='true' else 0
            yield f'if gn_file_name(name: {literal(name)}, edit dst: buf.as_mut_slice())!={n}: return false'
            if n: yield f'if not buf.as_slice().eq_at(0, {literal(file)}): return false'
            value=name if n else '-'
        if op=='logical': file,value=row
        n=len(row[-1])//2 if op=='unhex' else len(value)//2
        if op=='unhex':
            data,rc,value=row
            yield f'if gn_reload_decode(s: {literal(data)}, edit dst: buf.as_mut_slice())!={rc}: return false'
        else:
            yield f'if gn_logical_name(file: {literal(file)}, edit dst: buf.as_mut_slice())!={n}: return false'
        yield f'return buf.as_slice().eq_at(0,{literal(value)})'
    elif op=='coded':
        yield f'return gn_start_coded({literal(row[0])})=={row[1]}'
    elif op=='limit':
        yield f'return gn_reload_limit({row[0]})=={row[1]}'
    elif op=='root':
        yield f'return gn_default_store(platform: {row[0]}, home: {literal(row[1])}, xdg: {literal(row[2])}, app: {literal(row[3])})=={row[4]}'
    elif op=='grab':
        yield f'return gn_grab_words(start: {row[0]}, expected: {literal(row[1])})'
    elif op=='wheel':
        yield 'var a: FixedArray[u64, 3]=fixed_new()'
        yield f'if not gn_wheel(x: {row[1]}, y: {row[2]}, pixels: {row[0]}, scale_bits: f64_to_bits({row[3]}), edit dst: a.as_mut_slice()): return false'
        yield 'return '+' and '.join(f'a[{i}]=={v}' for i,v in enumerate(row[4:]))
    elif op=='observe':
        yield f'return gn_observe(streak: {row[0]}, shown: {row[1]}, frame: {row[2]})=={row[3]}'
    elif op=='turn':
        args=', '.join(f'{k}: {x}' for k,x in zip('bits seed action owed turns idle frames rests live uploads draws'.split(),row))
        yield f'return gn_run_turn({args})'
    elif op=='same':
        yield f'return gn_display_same(target: {literal(row[0])}, window: {literal(row[1])}, bgra: {row[2]})=={row[3]}'
    elif op in ('recover','renew','displays','poll'):
        name,params={'recover':('gn_recover','tries gives_up restored'),'renew':('gn_vulkan_due','replacements since gap'),
            'displays':('gn_displays','held window screenshot report'),'poll':('gn_display_poll','committed reads target armed window')}[op]
        args=', '.join(f'{k}: {x}' for k,x in zip(params.split(),row))
        value={'0':'0','1':'2','2':'1'}[row[-1]] if op=='poll' else row[-1]
        yield f'return {name}({args})=={value}'
    elif op=='choose':
        yield f'let start=gn_choice(bundle: {row[0]}, attempted: false, success: false)'
        yield f'if (start==1)!={row[2]}: return false'
        yield f'return (gn_choice(bundle: {row[0]}, attempted: {row[2]}, success: {row[1]})==2)=={row[3]}'
    elif op=='record':
        yield 'var buf: FixedArray[u8, 24]=fixed_new()'
        yield f'return gn_record_path(digest: {row[0]}, edit dst: buf.as_mut_slice()) and buf.as_slice().eq_at(0,{literal(row[1])})'
    elif op=='origin':
        n=len(row[3])//2
        yield f'var buf: FixedArray[u8, {n}]=fixed_new()'
        q=f'gn_shelf_origin(id: {row[0]}, facts: {literal(row[1])}, args: {literal(row[2])}, edit dst: buf.as_mut_slice()'
        yield f'if {q}.take_mut({n-1}))!={n} or buf[0]!=0: return false'
        yield f'return {q})=={n} and buf.as_slice().eq_at(0,{literal(row[3])})'
    elif op=='premul':
        yield 'var buf: FixedArray[u8, 10]=fixed_new()'
        yield f'let input={literal(row[0])}'
        yield 'for i in 0..<10: buf[i]=input[i]'
        yield 'let _=gn_premultiply(edit rows: buf.as_mut_slice())'
        yield f'return buf.as_slice().eq_at(0,{literal(row[1])})'
    elif op=='asset':
        n=len(row[2])//2
        yield 'var buf: FixedArray[u32, 2]=fixed_new()'
        yield f'let paths={literal(row[0])}'
        yield f'let found=gn_source_file(paths:, refusal: {literal(row[1])}, edit span: buf.as_mut_slice())'
        if n: yield f'return found and buf[1]==buf[0]+{n} and paths.eq_at(buf[0],{literal(row[2])})'
        else: yield 'return not found'
    elif op=='script':
        yield 'var s: FixedArray[u64, 4]=fixed_new()'
        yield 'var data: FixedArray[u8, 64]=fixed_new()'
        yield f's[0]={row[0]}'
        yield f'if gn_script(line: {literal(row[1])}, edit state: s.as_mut_slice(), edit data: data.as_mut_slice())!={row[2]}: return false'
        if row[-1]!='-': yield f'if not data.as_slice().eq_at(0,{literal(row[-1])}): return false'
        yield 'return '+' and '.join(f's[{i}]=={v}' for i,v in enumerate(row[3:7]))
    elif op in ('opening','blob'):
        if op=='opening':
            fn,keys='gn_open_case','seed missing trash status barriers left created'
        else:
            fn,keys='gn_blob_case','op seed existed name status flushed'
            row[3]=literal(row[3].encode().hex())
        yield 'return '+fn+'('+', '.join(k+': '+v for k,v in zip(keys.split(),row))+')'
    elif op=='order':
        names='z Z a _ a.a a2 a- Aa b 0 9 aa'.split()
        packed=b''.join(bytes([len(n)])+n.encode().ljust(64,b'\0') for n in names)
        yield 'var dst: FixedArray[u32, 12]=fixed_new()'
        yield f'if not gn_order_case(names: {literal(packed.hex())},edit order: dst.as_mut_slice()): return false'
        yield 'return '+' and '.join(f'dst[{i}]=={x}' for i,x in enumerate(row))
    elif op=='atlas':
        yield 'var buf: FixedArray[u8, 128]=fixed_new()'
        yield f'if not gn_atlas(sheet: {row[0]},red: {row[1]},edit page: buf.as_mut_slice()): return false'
        yield f'if gn_ink(pixels: buf.as_slice(),edits: 0)!={str(row[0]==row[1]).lower()}: return false'
        yield f'return buf.as_slice().eq_at(0,{literal(row[2])})'
    elif op=='verify':
        yield f'return gn_verify_edit(check: {row[0]},resized: {row[1]},checked: {row[2]},edits: {row[3]})=={row[4]}'
    elif op=='bind':
        i,player,a,k=row
        yield 'var d: FixedArray[u8, 25]=fixed_new()'
        yield f'if gn_wharf_key(index: {i},accepted: true,edit dst: d.as_mut_slice())!={int(player)*65536+len(k)*256+len(a)}: return false'
        yield f'return d.as_slice().eq_at(0,{literal((a+k).encode().hex())})'
    elif op=='picture':
        yield f'return GN_WHARF_WIDTH=={row[0]} and GN_WHARF_HEIGHT=={row[1]}'
    elif op=='pin':
        yield f'return gn_wharf_pin(manifest: {literal(row[0])},pin: {literal(row[2])},present: {row[1]})=={row[-1]}'
    elif op=='gate':
        app,apple,linux,msg=row
        n=len(msg)//2
        yield f'var b: FixedArray[u8, {max(1,n)}]=fixed_new()'
        call=f'gn_gate(app: {app},apple: {apple},linux: {linux},edit dst: b.as_mut_slice()'
        if n:
            yield f'if {call}.take_mut({n-1}))!={n} or b[0]!=0: return false'
        yield f'if {call})!={n}: return false'
        yield 'return true' if not n else f'return b.as_slice().eq_at(0,{literal(msg)})'
    elif op=='editor':
        reply,code,msg,*args=row
        yield 'var b: FixedArray[u8, 128]=fixed_new()'
        def editor(req,ans,h='-'):
            return f'gn_editor(previous: {req},reply: {ans},arg: {literal(h)},edit dst: b.as_mut_slice())'
        yield f'if {editor(0,0)}!={1+18*256} or not b.as_slice().eq_at(0,b"live-atlas.shaders"): return false'
        if code in ('5','6'):
            yield f'if {editor(1,reply)}!={int(code)+len(msg)//2*256}: return false'
            yield 'return true' if msg=='-' else f'return b.as_slice().eq_at(0,{literal(msg)})'
        else:
            yield f'if {editor(1,reply)}!=2: return false'
            for arg in args:
                if arg=='--check-window'.encode().hex():
                    yield f'return {editor(2,1,arg)}=={code}'
                    break
                yield f'if {editor(2,1,arg)}!=2: return false'
            else:yield f'return {editor(2,0)}=={code}'
    elif op=='fixture':
        game,seed,x,y,moths,producers,title=row
        yield 'var p: FixedArray[u64, 4]=fixed_new()'
        yield 'var b: FixedArray[u8, 13]=fixed_new()'
        yield f'if gn_fixture(game: {game},drift: {seed if game=="0" else 0},width: 960,height: 540,edit plan: p.as_mut_slice(),edit dst: b.as_mut_slice())!={len(title)//2}: return false'
        yield f'if not b.as_slice().eq_at(0,{literal(title)}): return false'
        for i,v in enumerate([seed,x,y,moths]):yield f'if p[{i}]!={v}: return false'
        for i,code in enumerate(producers):yield f'if gn_register(game: {game},index: {i})!={code}: return false'
        yield f'return gn_register(game: {game},index: {len(producers)})==0'
    elif op=='launch':
        game,baked,case,trace=row
        yield 'var b: FixedArray[u8, 13]=fixed_new()'
        prev='0'
        for step in trace:
            reply=([0,2,1,1][int(case)] if prev=='2' else 2 if case=='3' else 1) if prev in '23' else 0
            yield f'if gn_fixture_next(game: {game},baked: {baked},previous: {prev},reply: {reply},edit name: b.as_mut_slice())!={step}: return false'
            if step=='2':
                name=['drift.shaders','wharf.shaders'][int(game)]
                yield f'if not b.as_slice().eq_at(0,b"{name}"): return false'
            prev=step
        yield 'return true'
    elif op=='shader':
        start,case,trace,status,name,reason,msg=row
        first='0' if trace.startswith('1') else '1'
        yield f'if gn_bundle(request: {start},ok: true,missing: false)!={first}: return false'
        if first=='0':
            nxt='4' if trace=='1' else '1'
            yield f'if gn_bundle(request: 0,ok: {str(case!="0").lower()},missing: false)!={nxt}: return false'
        if trace.endswith('2'):
            yield f'if gn_bundle(request: 1,ok: {str(int(case)>=3).lower()},missing: {str(case=="1").lower()})!={status}: return false'
        if msg!='-':
            n=len(msg)//2
            yield f'var buf: FixedArray[u8, {n}]=fixed_new()'
            fn=f'gn_bundle_error(tag: {status},name: {literal(name)},cause: {literal(reason)},edit dst: buf.as_mut_slice()'
            yield f'if {fn}.take_mut({n-1}))!={n} or buf[0]!=0: return false'
            yield f'if {fn})!={n}: return false'
            yield f'return buf.as_slice().eq_at(0,{literal(msg)})'
        else: yield 'return true'
    elif op=='bundle':
        yield f'return gn_bundle(request: 1,ok: {row[0]},missing: {row[1]})=={row[2]}'
    elif op=='admit':
        yield f'return gn_metal_admit(made: {row[0]},apple: {row[1]})=={row[2]}'
    elif op=='prepare':
        args=', '.join(k+': '+v for k,v in zip('lost attached read expired held pace get calls status'.split(),row))
        yield f'return gn_prepare_case({args})'
    elif op=='measured':
        for name,values in [('r',row[:3]+[row[4]]),('p',[0,1,2,0,2,4,3,23])]:
            yield f'var {name}: FixedArray[u32, {len(values)}]=fixed_new()'
            for i,v in enumerate(values):yield f'{name}[{i}]={v}'
        yield f'return gn_vulkan_measured(reported: {row[3]},candidate: r.as_slice(),population: p.as_slice())=={row[-1]}'
    elif op=='restore':
        args=', '.join(k+': '+v for k,v in zip('store blob empty fault trace outcome'.split(),row))
        yield f'return gn_restore_case({args})'
    elif op=='apply':
        yield f'return gn_apply(flags: {row[0]},kind: {row[1]},w: {row[2]},h: 4,on: {row[3]},early: {row[4]},dropped: {row[5]})=={row[6]}'
    elif op=='ends':
        yield f'return gn_stop_ends(held: {row[0]},refused: {row[1]})=={row[2]}'
    elif op=='quote':
        size=len(row[1])//2
        yield f'var dst: FixedArray[u8, {size}]=fixed_new()'
        yield f'let s={literal(row[0])}'
        yield f'if gn_quote(s:,edit dst: dst.as_mut_slice().take_mut({size-1}))!={size} or dst[0]!=0: return false'
        yield f'return gn_quote(s:,edit dst: dst.as_mut_slice())=={size} and dst.as_slice().eq_at(0,{literal(row[1])})'
    elif op=='field':
        yield f'let s={literal(row[0])}'
        yield 'var dst: FixedArray[u8, 48]=fixed_new()'
        yield 'var bits: FixedArray[u64, 1]=fixed_new()'
        for i,v in enumerate(row[2:],1):
            yield f'if gn_json_value(s:,key: b"x",kind: {i},edit bits: bits.as_mut_slice())!={str(v!="-").lower()}: return false'
            if v!='-':yield f'if bits[0]!={v}: return false'
        yield 'let n=gn_json_string(s:,key: b"x",edit dst: dst.as_mut_slice())'
        if row[1]=='null': yield 'return n<0'
        else: yield f'return n=={len(row[1])//2} and dst.as_slice().eq_at(0,{literal(row[1])})'
    elif op=='work':
        yield 'var s: FixedArray[u64, 7]=fixed_new()'
        for item in row[:-7]:
            args=', '.join(k+': '+v for k,v in zip('kind a b c d'.split(),item.split(',')))
            yield f'if not gn_work({args},edit s: s.as_mut_slice()): return false'
        yield 'return '+' and '.join(f's[{i}]=={x}' for i,x in enumerate(row[-7:]))
    elif op=='fh':
        yield f'return gn_frame_hash({literal(row[0])})=={row[1]}'
    elif op=='rf':
        size=len(row[1])//2
        yield f'var dst: FixedArray[u8, {size}]=fixed_new()'
        yield f'if gn_report_float(bits: {row[0]}, edit dst: dst.as_mut_slice().take_mut({size-1}))!=-1: return false'
        yield f'return gn_report_float(bits: {row[0]}, edit dst: dst.as_mut_slice())=={size} and dst.as_slice().eq_at(0,{literal(row[1])})'
    elif op=='owner':
        size=len(row[-1])//2
        yield f'var dst: FixedArray[u8, {size}]=fixed_new()'
        call=f'gn_owner(instance: {row[0]}, a: {row[1]}, b: {row[2]}, key: {literal(row[3])}, edit dst: dst.as_mut_slice()'
        yield f'if {call}.take_mut({size-1}))!={size} or dst[0]!=0: return false'
        yield f'return {call})=={size} and dst.as_slice().eq_at(0,{literal(row[-1])})'
    elif op=='report_limit':
        yield f'return gn_report_limit({row[0]})=={row[1]}'
    elif op=='vis':
        yield 'var rect: FixedArray[u32, 4]=fixed_new()'
        for j,n in enumerate(row[:4]):
            yield f'rect[{j}]={n}'
        yield f'return gn_visible(width: 2, height: 2, rect: rect.as_slice())=={row[-1]}'
    elif op=='publish':
        yield f'return gn_trace_output(flags: {row[0]}, refused: {row[1]}, expected: {row[2]}, status: {row[3]})'
    else:
        raise ValueError(op)

def joined(files):
    deps={'assets':['bundle', 'shelf', 'vendor/base/codec'],'preview':['atlas'],'refusal':['bundle'],'malformed':['bundle', 'names', 'vendor/base/codec', 'vendor/game/durable/name'],'choice':['bundle'],'admission':['bundle','vendor/base/fields','vendor/base/number','vendor/base/codec','vendor/base/text','vendor/game/data/types','vendor/game/data/text','vendor/game/data/codec','vendor/game/data/digest','vendor/gpu/manifest/bytes','vendor/gpu/manifest/hash','vendor/game/render-core/types','vendor/game/render-core/keys/keys','examples'],'transaction':['writer','vendor/base/fields','vendor/base/number','vendor/base/codec','bundle','vendor/base/text','vendor/game/data/types','vendor/game/data/text'],'actions':['vendor/base/fields','vendor/base/number','vendor/base/codec','bundle','vendor/base/text','vendor/game/data/types','vendor/game/data/text'],'timing':['vendor/base/order'],'submission':['vendor/base/fields','vendor/base/number','vendor/base/codec','bundle','vendor/base/text','vendor/game/data/types','vendor/game/data/text'],'notices':['bundle','vendor/base/text','vendor/base/checksum'],'groups':['vendor/base/text'],'turn':['ledger'],'publication':['vendor/base/fields','vendor/base/number','vendor/base/text','vendor/base/codec','vendor/game/data/types','vendor/game/data/text','vendor/game/data/digest'],'reload':['vendor/base/fields','vendor/base/number','vendor/base/codec','vendor/base/text'],'examples':['bundle','vendor/base/text','vendor/base/codec','vendor/gpu/manifest/bytes','vendor/gpu/manifest/hash'],'store':['vendor/base/text','vendor/game/durable/name'],'script':['vendor/base/fields','vendor/base/number','vendor/base/codec','vendor/base/text','vendor/game/input/control'],'shelf':['vendor/base/codec'],'names':['vendor/base/codec','vendor/game/durable/name'],'command':['vendor/base/fields','vendor/base/number'],'pacing':['types'],'png':['vendor/base/checksum']}
    names=list(dict.fromkeys([d for f in files for d in deps.get(f,[])]+files))
    source=''.join(line+'\n' for f in names for line in Path(f+'.lsrk').read_text().splitlines() if not line.startswith('from '))

    declared=Counter(re.findall(r'(?m)^(?:pub )?(?:fn|record|const|sum|owner) +(\w+)',source))
    duplicates=[k for k,n in declared.items() if n>1]
    assert not duplicates,duplicates
    return source

def program(files):
    source=joined(files)
    for f in files:
        p=Path('oracle',f+'.txt')
        if p.exists():
            for i,line in enumerate(p.read_text().splitlines()):
                source+=f'pub fn test_gn_{f}_{i}() -> bool:\n'
                source+=''.join('\t'+s+'\n' for s in replay(line))
        p=Path('oracle',f+'_test.lsrk')
        if p.exists(): source+=p.read_text()+'\n'
    return source

if __name__=='__main__':
    print(program(sys.argv[1:]))
