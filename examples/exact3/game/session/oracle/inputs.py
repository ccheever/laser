import policies
from pathlib import Path as P
def harvest(r,w,compile_rust,run):
    src=r/'session/src'
    readers(src,w)
    step_sources(src,w)
    devices(src,w)
    policies.harvest(src,w)
    cases=(r/'session/tests/admit.rs').read_text()
    def span(a,b):
        return cases[cases.index(a):cases.index(b,cases.index(a))]
    script=span('fn pointer(','fn pause(')+span('type Turn =','/// The script run')+span('use PointerPhase::{','/// Each script, taped')
    (w/'scripts.rs').write_text(script)
    contact=(src/'tape.rs').read_text().split('pub(crate) fn contact(')[1]
    (w/'contact.rs').write_text('fn contact('+contact)
    (w/'held.rs').write_bytes((src/'held.rs').read_bytes())
    (w/'restore_methods.rs').write_text('impl Rules {'+(src/'settings.rs').read_text().split('impl<V: crate::ViewStorage> Session<V> {')[1])
    (w/'settings.rs').write_bytes(P('oracle/settings.rs').read_bytes())
    (w/'inputs.rs').write_bytes(P('oracle/inputs.rs').read_bytes())
    compile_rust(w/'inputs.rs',w/'inputs')
    rows=w/'inputs.txt'
    run(w/'inputs',cwd=r,extra={'ROWS':str(rows)})
    return rows.read_text()

def replay(text):
    private=[P('oracle/'+x+'.lsrk').read_text().split('pub fn test_gs_',1) for x in ['advance','settings']]
    tests=[a for a,b in private]+['pub fn test_gs_'+b for a,b in private]
    def literal(x):
        return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(x.replace('-','')))+'"'

    for i,line in enumerate(text.splitlines()):
        op,*args=line.split()
        code=f'pub fn test_gs_{op}_{i}() -> bool:\n'
        if op in ("queue","work"):continue
        policy=policies.replay(op,args)
        if policy:
            fn,body=policy
            code=f'pub fn test_gs_policy_{fn}_{i}() -> bool:\n'+body
        elif op=='raw':
            t,n,pressed,bits,tag,index,down=args
            code+=f'\tlet r=gs_read_control(raw: {t}, connection: {n}, pressed: {pressed}, bits: {bits})\n'
            code+=f'\treturn r.tag=={tag} and r.index=={index} and r.down=={down}\n'
        elif op=='same':
            t,u,i,j,a,b,eq,v=args
            code+=f'\treturn gs_same_control(left: {t}, right: {u}, pad_a: {i}, pad_b: {j}, axis_a: {a}, axis_b: {b}, equal: {eq})=={v}\n'
        elif op=='control':
            t,i,read,id,event,query,pad,action,bits,down,kept=args
            code+=f'\tlet c=gs_control(tag: {t}, index: {i}, as_read: {read})\n'
            code+=f'\tif c.connection!={id} or c.event!={event} or c.query!={query} or c.pad!={pad} or c.action!={action}: return false\n'
            code+=f'\treturn gs_query_result(query: c.query, axis_bits: {bits}, down: {down})=={kept}\n'
        elif op=='binding':
            expected,*args=args
            code+='\tvar hash=gs_binding_start()\n'
            while args:
                player,name,axis,zone,scale,n,*args=args
                code+=f'\tlet _=gs_binding_row(edit hash:, player: {player}, target: b"{name}", count: {n})\n'
                for _ in range(int(n)):
                    control=args.pop(0)
                    code+=f'\tlet _=gs_binding_control(edit hash:, name: b"{control}")\n'
                code+=f'\tlet _=gs_binding_shape(edit hash:, axis: {axis}, dead_zone: {zone}, scale: {scale})\n'
            code+=f'\treturn gs_binding_digest(hash)=={expected}\n'
        elif op=="axis":
            y,x,v=args
            code+=f'\treturn gs_pad_standard_axis(vertical: {y}, bits: {x})=={v}\n'
        elif op=="hostpad":
            joined,event,v=args
            code+=f'\treturn gs_host_pad(joined: {joined}, event: {event})=={v}\n'
        elif op=="resume":
            v,*rows=args
            code+=f'\tvar held: FixedArray[u32, {max(1,len(rows))}]=fixed_new()\n'
            for j,x in enumerate(rows):code+=f'\theld[{j}]={x}\n'
            code+=f'\treturn gs_resume_check(held.as_slice().take({len(rows)}))=={v}\n'
        elif op=="units":
            x,a,b,valid=args
            code+=f'\tif gs_units(bits: {x}, away: false)!=as_i32({int(a)%2**32}) or gs_units(bits: {x}, away: true)!=as_i32({int(b)%2**32}): return false\n'
            code+=f'\treturn gs_travel_valid(x: f64_from_bits({x}), y: 0.0)=={valid} and gs_travel_valid(x: 0.0, y: f64_from_bits({x}))=={valid}\n'
        elif op=='wheel':
            x,y,d,held,tag,*parts=args
            code+=f'\tlet p=gs_wheel_add(x: f64_from_bits({x}), y: f64_from_bits({y}), distance: f64_from_bits({d}), held: f64_from_bits({held}))\n'
            for field,value in zip(['x','y','unit'],parts):code+=f'\tif f64_to_bits(p.{field})!={value}: return false\n'
            code+=f'\treturn p.tag=={tag}\n'
        elif op=='source':
            x,y,at,total=args
            if total=='1' and x=='0':
                sources='\tvar keys: FixedArray[f64, 12]=fixed_new()\n'
                live=0
            sources+=f'\tif gs_source(edit keys: keys.as_mut_slice(), n: {live}, x: f64_from_bits({x}), y: f64_from_bits({y}))!={at}: return false\n'
            live=int(total)
            code+=sources+'\treturn true\n'
        elif op=='blend':
            op,d,bits,n,*parts=args
            code+='\tvar src: FixedArray[f64, 4]=fixed_new()\n\tvar dst: FixedArray[f64, 24]=fixed_new()\n'
            for j,value in enumerate(parts[:int(n)]):code+=f'\tsrc[{j}]=f64_from_bits({value})\n'
            answer=parts[int(n):]
            code+=f'\tlet count=gs_merge_source(edit dst: dst.as_mut_slice(), n: 1, src: src.as_slice().take({n}), unit_size: f64_from_bits({d}), op: {op})\n'
            code+=f'\tif count!={len(answer)}: return false\n'
            for j,value in enumerate(answer):code+=f'\tif f64_to_bits(dst[{j}])!={value}: return false\n'
            code+=f'\treturn gs_wheel_axis(dst.as_slice().take(count))=={bits}\n'
        elif op=='delivery':
            status,now,early,single,quiet,retag,keep,nxt,history,confirmed,simulated,lifetime,cursor,*rows=args
            old=int(status)
            code+=f'''	let plan=gs_delivery(history: 10, number: 5, installed: {str(old!=0).lower()}, same: {str(old==1).lower()}, quiet: {quiet}, early: {early}, single: {single}, retag: {retag})
	if plan.history!={history} or plan.next!={nxt} or plan.number!=5: return false
	if plan.reset!={int(old!=1)} or plan.early!={int(early=="true")} or plan.clear!={int(single=="true")} or plan.retag!={int(retag=="true")}: return false
	var readers: FixedArray[u64, 1]=fixed_new()
	if gs_subscribe(edit readers: readers.as_mut_slice(), count: 0, next: plan.number)!=0 or readers[0]!={cursor}: return false
'''
            if early=='true':
                assert simulated==now
                code+=f'\tif gs_confirm_before({now})!={confirmed}: return false\n'
            assert lifetime=='1'
            replaced=old==2 and quiet=='false'
            code+=f'\tif plan.replace!={int(replaced)}: return false\n'
            if single=='false':
                number,hist,msg,*rows=rows
                assert msg=='99' and number=='5'
                code+=f'\tif gs_entry_history(plan:, prior: 9, outbound: true)!={hist}: return false\n'
                if replaced:
                    number,hist,msg,*rows=rows
                    code+=f'\tlet change=gs_delivery_entry(plan:, index: 0, replacement: true)\n\tif change.tag!=2 or change.history!={hist} or change.previous!={int(msg)-100} or plan.number!={number}: return false\n'
            index=0
            for payload in (0,99,3,4):
                if early=='true':
                    wanted=bool(rows and rows[2]==str(payload))
                    code+=f'\tif gs_cue_eligible(cue: {str(payload!=99).lower()}, tick: {payload}, simulated: 3)!={str(wanted).lower()}: return false\n'
                    if not wanted:continue
                if keep=='true' and payload!=99:continue
                number,hist,msg,*rows=rows
                assert int(msg)==payload
                code+=f'\tlet e{index}=gs_delivery_entry(plan:, index: {index}, replacement: false)\n\tif e{index}.tag!=1 or e{index}.history!={hist} or e{index}.token!={index} or plan.number!={number}: return false\n'
                index+=1
            assert not rows
            code+='\treturn true\n'
        elif op=="travel":
            x,y,u,v,d,hi,lo,grid,step,*out=args
            code+='\tvar t: FixedArray[f64, 8]=fixed_new()\n\tvar r: FixedArray[f64, 12]=fixed_new()\n\tvar n: u32=1\n'
            for a in [x,y]:code+=f'\tn=gs_sum_add(edit terms: t.as_mut_slice(), n:, value: f64_from_bits({a}))\n'
            code+=f'\tn=gs_product(edit terms: t.as_mut_slice(), n:, x: f64_from_bits({u}), y: f64_from_bits({v}))\n'
            code+='\tlet terms=t.as_slice().take(n)\n'
            for low,val in [('true',lo),('false',hi)]:code+=f'\tif f64_to_bits(gs_sum_part(terms:, low: {low}))!={val}: return false\n'
            code+=f'\tif gs_grid(terms)!=as_i32({int(grid)%2**32}): return false\n'
            code+=f'\tif gs_step(terms:, distance: f64_from_bits({d}), edit rest: r.as_mut_slice())!={int(step)*len(out)}: return false\n'
            src='terms' if step=='0' else 'r'
            if step=='0':code+=f'\tif n!={len(out)}: return false\n'
            for j,val in enumerate(out):code+=f'\tif f64_to_bits({src}[{j}])!={val}: return false\n'
            code+='\treturn true\n'
        elif op=="advance":
            a,b,c,d,e,f=args
            code+=f"\treturn gs_steps(flags: {a}, failure: {b}, history: {c}, error: {d}, nudge: {e}, settled: {f})\n"
        elif op=='binding_failure':
            wire,failed,code_expected=args
            code+=f'''	let src={literal(wire)}
	let h=gs_settings_header(src)
	if h.error!=0 or h.present!=1: return false
	let status=gs_binding_result(header: h, refused: {failed})
	if status!=0: return status=={code_expected}
	var rows: FixedArray[u64, 2]=fixed_new()
	let v=gs_decode_volumes(src:, header: h, edit rows: rows.as_mut_slice())
	return v.error=={code_expected}
'''
        elif op=="settings":
            b,err,*answer=args
            code+=f'\treturn gs_check_settings(b: {literal(b)}, expected: {literal(answer[0] if answer else "")}, err: {err})\n'
        elif op=='restore':
            present,installed,only,fail,called,failed,binding,bus,level=args
            code+=f'''	facets fuel
	var rows: FixedArray[u64, 2]=fixed_new()
	var copy: FixedArray[u64, 2]=fixed_new()
	rows[0]=15
	rows[1]=300
	var active: u32={10 if installed=="true" else 0}
	var action=gs_restore(request: 0, present: {present}, installed: {installed}, only_levels: {only}, failed: false)
	if action!={called if called!="0" else 3}: return false
	if action==1 or action==2:
		action=gs_restore(request: action, present: {present}, installed: {installed}, only_levels: {only}, failed: {fail})
		if action==3: active=20
	if action!={4 if failed=="true" else 3}: return false
	if action==3:
		rows[0]=29
		rows[1]=700
	if gs_volume_snapshot(rows: rows.as_slice(), edit dst: copy.as_mut_slice())!=1: return false
	return active=={binding} and copy[0]=={bus} and copy[1]=={level}
'''
        elif op=='volume':
            bus,level,n=args
            if bus=='9' and level=='250':
                seq=code+'\tvar pairs: FixedArray[u64, 16]=fixed_new()\n'
                count=0
            seq+=f'\tif gs_set_volume(edit rows: pairs.as_mut_slice(), n: {count}, bus: {bus}, level: {level})!={n}: return false\n'
            count=int(n)
            if level!='1001':continue
            code=seq+'\treturn pairs[0]==0 and pairs[2]==2 and pairs[4]==9 and pairs[5]==600\n'
        elif op=='pixels':
            w,h,s,v=args
            code+=f'\treturn gs_pixels(w: f32_from_bits({w}), h: f32_from_bits({h}), scale: f32_from_bits({s}))=={v}\n'
        else:
            if op=='hold':
                a,b,c,d,e,v,*rows=args
                call=f'gs_hold(rows: r, key: {a}, pos: {b}, anchor: {c}, anchored: {d}, latest_only: {e})'
            else:
                at,v,*rows=args
                call=f'gs_take_moves(rows: r, at: {at})'
            code+=f'\tvar a: FixedArray[u64, {max(1,len(rows))}]=fixed_new()\n'
            for j,x in enumerate(rows):code+=f'\ta[{j}]={x}\n'
            code+=f'\tlet r=a.as_slice().take({len(rows)})\n\tif {call}!={v}: return false\n'
            ids=list(range(len(rows)//2))
            capacity=len(ids)+(op=='hold')
            if op=='hold':
                at=int(v)&0xffffffff
                ids[at:at+(int(v)>>32)]=[len(ids)]
                count=len(ids)
                owner=call.replace('gs_hold','gs_store_move')
            else:
                at=int(at)
                end=at+int(v)
                count=len(ids)-int(v)
                ids=ids[:at]+ids[end:]+ids[at:end]
                owner=call.replace('gs_take_moves','gs_release_move')
            code+=f'\tvar ids: FixedArray[u32, {capacity}]=fixed_new()\n'
            code+=f'\tif {owner[:-1]}, edit order: ids.as_mut_slice())!={count}: return false\n'
            for j,val in enumerate(ids):
                code+=f'\tif ids[{j}]!={val}: return false\n'
            code+='\treturn true\n'
        tests.append(code)
    return "".join(tests)+reader_tests(text)
def readers(src,w):
    q=(src/'deliver.rs').read_text()
    head=q[q.index('pub const KEPT'):q.index('pub(crate) fn seed(')]
    macro=q[q.index('macro_rules! seeded'):q.index('/// Holds confirmation')]
    methods=q[q.index('    pub(crate) fn reader('):]
    (w/'delivery.rs').write_text(head+macro+q[q.index('impl Deliveries {'):])
    (w/'queue.rs').write_text(head+macro+'impl Deliveries {\n'+methods)
    counts=(src/'publications/work.rs').read_text()
    (w/'counts.rs').write_text(counts.replace('use exact_game_core::Looks;', 'use super::Looks;'))
    (w/'readers.rs').write_bytes(P('oracle/readers.rs').read_bytes())

def reader_tests(text):
    q=''
    work='pub fn test_gs_work() -> bool:\n\tvar c=GsWork(visits: 0, lookups: 0, callbacks: 0, seen_cmp: 0, seen_shift: 0, comparisons: 0, shifts: 0)\n\tvar dst: FixedArray[u64, 7]=fixed_new()\n'
    for i,line in enumerate(text.splitlines()):
        op,*args=line.split()
        if op=='work':
            code,a,b,*values=args
            work+=f'\tif not gs_work(edit w: c, op: {code}, comparisons: {a}, shifts: {b}): return false\n'
            work+='\tif not gs_publication_reader_work(w: c, comparisons: 11, shifts: 19, edit dst: dst.as_mut_slice()): return false\n'
            for j,v in enumerate(values):
                work+=f'\tif dst[{j}]!={v}: return false\n'
        if op!='queue':continue
        nxt,first,a,b,low,remain,*rest=map(int,args)
        ack,again,left=rest[6:9]
        nums=rest[9:]
        cut=len(nums)-remain
        q+=f'pub fn test_gs_queue_{i}() -> bool:\n\tvar readers: FixedArray[u64, 2]=fixed_new()\n\treaders[0]={a}\n\treaders[1]={b}\n'
        q+=f'\tvar v: FixedArray[u64, {max(1,len(nums))}]=fixed_new()\n'
        for j,x in enumerate(nums):q+=f'\tv[{j}]={x}\n'
        q+=f'\tlet numbers=v.as_slice().take({len(nums)})\n'
        q+=f'\tif gs_first(first: {first}, next: {nxt}, readers: readers.as_slice())!={low}: return false\n'
        q+=f'\tif gs_partition(numbers:, first: {low})!={cut}: return false\n\tlet kept=numbers.tail({cut})\n'
        for j,same in enumerate(['true','true','false']):
            lost,n=rest[2*j:2*j+2]
            q+=f'\tlet r{j}=gs_unread(numbers: kept, readers: readers.as_slice(), index: {j%2}, first: {low}, same: {same}, unowned: false, lost_only: false)\n'
            if n==4294967295:q+=f'\tif r{j}.valid!=0: return false\n'
            else:q+=f'\tif r{j}.valid!=1 or r{j}.lost!={lost} or r{j}.start!={remain-n}: return false\n'
        q+=f'\tif not gs_ack(edit readers: readers.as_mut_slice(), index: 0, next: {nxt}): return false\n'
        q+=f'\tif readers[0]!={ack} or readers[1]!={b}: return false\n'
        q+=f'\treturn gs_first(first: {low}, next: {nxt}, readers: readers.as_slice())=={again} and gs_partition(numbers: kept, first: {again})=={remain-left}\n'
    return q+work+'\treturn true\n'

def step_sources(src,w):
    (w/'advance.rs').write_bytes(P('oracle/advance.rs').read_bytes())
    (w/'reload.rs').write_text('pub fn staged_advance_refused()->u32{10}')
    steps='use crate::reload;\nimpl Driver {\n'
    for path,fn in [('lib','advance_by'),('hosted/native','advance_by_timed')]:
        body=(src/(path+'.rs')).read_text()
        start=body.index('    fn '+fn+'(')
        steps+=body[start:body.index('\n    }',start)+6]+'\n'
    (w/'steps.rs').write_text(steps+'}\n')

def devices(src,w):
    data=(src/'devices/data.rs').read_text()
    methods=(src/'devices.rs').read_text()
    travel=(src/'devices/travel.rs').read_text()
    def body(text,start):
        a=text.index(start)
        end='\n'+start[:len(start)-len(start.lstrip())]+'}'
        return text[a:text.index(end,a)+len(end)]+'\n'
    code=body(methods,'fn units(')+body(travel,'#[derive(Default, Clone)]')+body(travel,'impl Sum {')
    code+=travel[travel.index('#[derive(Default)]'):travel.index('impl Devices {')]
    code+='#[derive(PartialEq,Clone)]\n'+body(data,'pub enum Held {')+'impl Held {\n'
    for fn in ['read','same','pad','told','action','kept']:
        code+=body(data,'    pub(super) fn '+fn+'(')
    code+='}\n'+body(data,'pub(super) fn digest(')
    code+=body(data,'pub(super) fn check(')+'impl Host {\n'+body(methods,'    pub fn host_pad(')+'}\n'
    (w/'arithmetic.rs').write_text(code)
    (w/'devices.rs').write_bytes(P('oracle/devices.rs').read_bytes())
