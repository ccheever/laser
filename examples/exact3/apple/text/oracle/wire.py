from replay import *
from probe import tree

def capture_wire():
    src=(Path(os.environ['RUST_TREE'])/'apple/src/tier2_text.rs').read_text()
    writer=src[src.index('fn append_visible_record'):src.index('#[repr(C)]')].replace('#[cfg(feature = "tier2-stress-lab")]','')
    header=src[src.index('    let total_height ='):src.index('    *out_len = wire.len();')].replace('corpus.paragraphs','lines')
    source=(root/'oracle/wire.rs').read_text().replace('// WRITER',writer).replace('// HEADER',header)
    (tree/'apple/examples/trace_wire.rs').write_text(source)
    data=run(['cargo','run','--offline','--locked','-p','exact-apple-session','--example','trace_wire'],cwd=tree)
    path=root/'oracle/wire.jsonl'
    if 'refresh' in sys.argv:path.write_text(data)
    assert data==path.read_text()

def wire_tests():
    result=''
    for i,row in enumerate((root/'oracle/wire.jsonl').read_text().splitlines()):
        lines,glyphs,expected=json.loads(row)
        size=len(expected)-28
        steps=array('l',lines or [0])+array('g',glyphs or [0])+[
            'var progress: FixedArray[u32, 5]=fixed_new()','progress[2]=1',
            'var head: FixedArray[u8, 28]=fixed_new()',f'var wire: FixedArray[u8, {size}]=fixed_new()']
        for j in range(i):
            _,block,_,_,height,n=lines[6*j:6*j+6]
            signed=lambda x:x if x<2147483648 else x-4294967296
            steps+=[f'if not apple_text_place(edit progress: progress.as_mut_slice(), block: {signed(block)}, height: {signed(height)}, lines: {4294967295 if j==3 else n}): return false']
        args=f'index: 9, y: 1083179008, height: 1094975488, lines: l.as_slice().take({len(lines)}), glyphs: g.as_slice().take({len(glyphs)})'
        steps+=[f'if not apple_session_stress_reflow(progress: progress.as_slice(), count: {i}, nanos: 0x123456789abcdef0, edit wire: head.as_mut_slice()): return false',
                f'if not head.as_slice().eq_at(0,{octets(expected[:28])}): return false',
                f'if apple_text_record({args}, edit dst: wire.as_mut_slice().take_mut({size-1}))!=-1: return false',
                f'if apple_text_record({args}, edit dst: wire.as_mut_slice())!={size}: return false',
                f'return wire.as_slice().eq_at(0,{octets(expected[28:])})']
        result+=test('record_'+str(i),steps)
    src=(Path(os.environ['RUST_TREE'])/'apple/src/tier2_text.rs').read_text()
    samples=re.findall(r'\(Direction::(Ltr|Rtl), "(.*)"\),',src)
    assert len(samples)==12
    for idx,(d,text) in enumerate(samples):
        data=text.encode()
        tag=len(data)+(2147483648 if d=='Rtl' else 0)
        result+=test('sample_'+str(idx),[
            f'var buf: FixedArray[u8, {len(data)}]=fixed_new()',
            f'if apple_session_stress_prepare(index: {idx}, edit dst: buf.as_mut_slice().take_mut({len(data)-1}))!=0: return false',
            f'if apple_session_stress_prepare(index: {idx+12}, edit dst: buf.as_mut_slice())!={tag}: return false',
            f'return buf.as_slice().eq_at(0,{octets(data)})'])
    sweep=src.split('const SWEEP: [f64; 8] = [')[1].split('];')[0]
    result+=test('widths',['return '+' and '.join(f'apple_text_sweep({i})=={int(float(v))}' for i,v in enumerate(sweep.split(',')))])
    return result+(root/'oracle/tier_private.lsrk').read_text()

if __name__=='__main__':
    capture_wire()
    print(check('wire',tier_source()+wire_tests()))

def records(count):
    # Compile the same private Rust writer against its normal scene dependency.
    sample=tree/'apple/examples/trace_wire.rs'
    target=sample.with_name('trace_record.rs')
    prelude=f'#[allow(dead_code,unused_imports)] #[path="{work}/tierabi/tier.rs"] mod k;\n#[link(name="appletexttier",kind="static")] extern "C" {{}}\n'
    target.write_text(prelude+sample.read_text().split('fn main()')[0]+(root/'oracle/record.rs').read_text())
    try:
        out=run(['cargo','rustc','--offline','--locked','-p','exact-apple-session','--example','trace_record','--','-O','-Lnative='+str(work)],cwd=tree)
        n=int(run([work.parent/'debug/examples/trace_record',str(count)]))
        assert n>=count
        return n
    finally:
        target.unlink()
