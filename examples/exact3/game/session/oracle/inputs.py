from pathlib import Path as P
def harvest(r,w,compile_rust,run):
    src=r/'session/src'
    cases=(r/'session/tests/admit.rs').read_text()
    def span(a,b):
        return cases[cases.index(a):cases.index(b,cases.index(a))]
    script=span('fn pointer(','fn pause(')+span('type Turn =','/// The script run')+span('use PointerPhase::{','/// Each script, taped')
    (w/'scripts.rs').write_text(script)
    contact=(src/'tape.rs').read_text().split('pub(crate) fn contact(')[1]
    (w/'contact.rs').write_text('fn contact('+contact)
    (w/'held.rs').write_bytes((src/'held.rs').read_bytes())
    (w/'inputs.rs').write_bytes(P('oracle/inputs.rs').read_bytes())
    compile_rust(w/'inputs.rs',w/'inputs')
    rows=w/'inputs.txt'
    run(w/'inputs',cwd=r,extra={'ROWS':str(rows)})
    return rows.read_text()

def replay(text):
    tests=[]
    for i,line in enumerate(text.splitlines()):
        op,*args=line.split()
        code=f'pub fn test_gs_{op}_{i}() -> bool:\n'
        if op=='pixels':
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
    return ''.join(tests)
