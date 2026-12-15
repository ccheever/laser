from pathlib import Path as P
def harvest(r,w,compile_rust,run):
    src=r/'session/src'
    readers(src,w)
    step_sources(src,w)
    cases=(r/'session/tests/admit.rs').read_text()
    def span(a,b):
        return cases[cases.index(a):cases.index(b,cases.index(a))]
    script=span('fn pointer(','fn pause(')+span('type Turn =','/// The script run')+span('use PointerPhase::{','/// Each script, taped')
    (w/'scripts.rs').write_text(script)
    contact=(src/'tape.rs').read_text().split('pub(crate) fn contact(')[1]
    (w/'contact.rs').write_text('fn contact('+contact)
    (w/'held.rs').write_bytes((src/'held.rs').read_bytes())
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
        if op=="advance":
            a,b,c,d,e,f=args
            code+=f"\treturn gs_steps(flags: {a}, failure: {b}, history: {c}, error: {d}, nudge: {e}, settled: {f})\n"
        elif op=="settings":
            b,err,*answer=args
            code+=f'\treturn gs_check_settings(b: {literal(b)}, expected: {literal(answer[0] if answer else "")}, err: {err})\n'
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
            code+=f'\tlet r=a.as_slice().take({len(rows)})\n\treturn {call}=={v}\n'
        tests.append(code)
    return "".join(tests)+reader_tests(text)
def readers(src,w):
    q=(src/'deliver.rs').read_text()
    head=q[q.index('pub const KEPT'):q.index('pub(crate) fn seed(')]
    macro=q[q.index('macro_rules! seeded'):q.index('/// Holds confirmation')]
    methods=q[q.index('    pub(crate) fn reader('):]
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
