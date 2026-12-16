"""Exercise the unchanged private Rust decoder and its typed K adapter."""
from pathlib import Path
import shutil,struct
from replay import lit

def compare(run,oracle,w):
    s=(run.tree/'cli/src/lib.rs').read_text()
    (w/'decode.rs').write_text('pub '+s[s.index('fn decode('):s.index('/// [\x60run\x60]')])
    parse=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'reader.rs').write_text(parse[parse.index('pub(crate) struct Reader'):parse.index('fn count(n:')])
    shutil.copy(oracle/'args_cases.rs',w)
    shutil.copy(oracle/'adapter/args.rs',w)
    run.link(w/'args_cases.rs','arguments','-L','.','-lstatic=manual')
    run.report['os_arguments']=int(run.run(w/'arguments'))
    assert run.report['os_arguments']==100008
    assert (w/'arguments.bin').read_bytes()==(oracle/'arguments.bin').read_bytes()

def replay(oracle):
    data=(oracle/'arguments.bin').read_bytes()
    pos=0
    def field():
        nonlocal pos
        n,=struct.unpack_from('<I',data,pos)
        pos+=4+n
        return data[pos-n:pos]
    out=['''fn xp_args_test(raw,want: Slice[u8]) -> bool:
	facets fuel
	var line: FixedArray[u8,512]=fixed_new()
	var bad: FixedArray[u32,32]=fixed_new()
	var dst: FixedArray[u8,4096]=fixed_new()
	let n=xcli_os_args(raw:,edit line: line.as_mut_slice(),edit bad: bad.as_mut_slice(),edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)''']
    while pos<len(data):
        raw,want=field(),field()
        out.append(f'''pub fn test_xcli_args_{len(out)-1}() -> bool:
	facets fuel
	return xp_args_test(raw: {lit(raw)},want: {lit(want)})''')
    assert len(out)==20 and pos==len(data)
    return '\n'.join(out)+'\n'

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('operation ordinal','return i+1','return i',1),
        ('first nonflag','not seen and','seen and',1),
        ('strict','b"--strict"','b"--Strict"',4),
        ('json','b"--json"','b"--JSON"',4),
        ('encoding','UTF-8 text','utf-8 text',8),
        ('lossy position','bad[errors]=i+1','bad[errors]=i',8),
        ('invalid verb','if errors!=0: verb=0','if errors==0: verb=0',8),
    ]
    return refuse(run,body,tests,['arguments'],[(a,b,c,'args_'+str(i)) for a,b,c,i in seeds],7,'process')
