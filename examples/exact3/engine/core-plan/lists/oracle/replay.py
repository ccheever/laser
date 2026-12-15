from pathlib import Path

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def suite():
    lines=[Path('oracle/margin.lsrk').read_text()]
    lines+=['@export_abi','pub fn test_cp_lists_margin() -> u32:']
    for i,line in enumerate(Path('oracle/margin.tsv').read_text().splitlines(),1):
        s,p,*args=line.split('\t')
        args=[p,int(not args)]+(args or [0]*6)
        call='s:'+literal(bytes.fromhex(s))+''.join(f',{k}:{v}' for k,v in zip('port status a b x y r t'.split(),args))
        lines.append(f'\tif not cp_lists_compare({call}): return {i}')
    lines.append('\treturn 0\n')
    return '\n'.join(lines)
