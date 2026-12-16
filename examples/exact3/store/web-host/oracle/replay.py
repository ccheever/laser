from pathlib import Path
import struct, sys

def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
def words(values):
    return literal(b''.join(struct.pack('<I',int(x)) for x in values))

def program():
    source=''.join(Path(f).read_text()+'\n' for f in Path('order').read_text().split())
    tests=Path('oracle/replay.lsrk').read_text()
    tests+='pub fn test_wh_rate() -> bool:\n'
    for row in Path('oracle/rate.txt').read_text().splitlines():
        x,y=row.split()
        tests+=f'\tif wh_rate({x})!={y}: return false\n'
    tests+='\treturn true\n'
    debt=[]
    file=['pub fn test_wh_file_trace() -> bool:','\tvar c: FixedArray[u64,4]=fixed_new()','\tvar s: FixedArray[u64,2]=fixed_new()','\tvar l: FixedArray[u64,2]=fixed_new()','\tc[1]=8192','\tc[3]=2','\ts[1]=1','\tl[1]=1']
    packets=[]
    for row in Path('oracle/trace.txt').read_text().splitlines():
        tag,*args=row.split()
        if tag=='D':debt.extend(args)
        if tag=='F':file.append(f'\tif not wh_check_step(edit c: c.as_mut_slice(), edit slots: s.as_mut_slice(), edit lengths: l.as_mut_slice(), r: {words(args)}): return false')
        if tag=='P':
            mode,data,*expected=args
            packets.append(f'\tif not wh_check_packet(mode: {mode}, data: {literal(bytes.fromhex(data[1:]))}, expected: {words(expected)}): return false')
    for i in range(0,len(debt),225):
        tests+=f'pub fn test_wh_debt_{i}() -> bool:\n\treturn wh_check_debt({words(debt[i:i+225])})\n'
    for i in range(0,len(packets),15):
        tests+=f'pub fn test_wh_packet_{i}() -> bool:\n'+'\n'.join(packets[i:i+15])+'\n\treturn true\n'
    tests+='\n'.join(file)+'\n\treturn true\n'
    return source,tests
if __name__=='__main__':Path(sys.argv[1]).write_text(''.join(program()))
