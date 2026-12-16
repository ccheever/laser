from pathlib import Path
oracle=Path('oracle')
def tests():
    rows = (oracle/'clock.txt').read_text().splitlines()
    lines = []
    for i,row in enumerate(rows):
        if i%16==0:
            lines += ['@export_abi',f'pub fn test_jc_clock_{i}() -> bool:']
        s,n,t,m,y = row.split()
        lines.append(f'\tif jc_clock(limit: {s}, ns: {n}, elapsed: {t}, sub: {m})!={y}: return false')
        if i%16==15 or i+1==len(rows):
            lines.append('\treturn true')
    for i,row in enumerate((oracle/'process.txt').read_text().splitlines()):
        ops = [token.split('/') for token in row.split()]
        lines += ['@export_abi',f'pub fn test_jc_process_{i}() -> bool:']
        for (op,result), (want,_) in zip([('0','0')]+ops,ops):
            lines.append(f'\tif jc_output(op: {op}, result: {result})!={want}: return false')
        lines.append('\treturn true')
    return '\n'.join(lines)+'\n'+(oracle/'private.lsrk').read_text()

