from pathlib import Path
def lit(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def names():
    lines=[]
    for i,line in enumerate(Path('oracle/names.tsv').read_text().splitlines()):
        raw,spans=line.split('\t')
        words=spans.split(',') if spans else []
        lines.extend([f'pub fn test_cli_fw_names_{i}() -> bool:',
                      '\tvar dst: FixedArray[u32,128]=fixed_new()',
                      f'\tif cli_row_names(value: {lit(bytes.fromhex(raw))}, edit spans: dst.as_mut_slice())!={len(words)}: return false'])
        for j,v in enumerate(words): lines.append(f'\tif dst[{j}]!={v}: return false')
        lines.append('\treturn true')
    return "\n".join(lines)+"\n"+Path("oracle/guards.lsrk").read_text()

def checker():
    lines=[]
    events=bytes(map(int,Path("oracle/checker.tsv").read_text().split()))
    lines.append(Path("oracle/checker.lsrk").read_text())
    lines.append("pub fn test_cli_fw_checker() -> bool:\n\treturn cli_fw_events("+lit(events)+")")
    return '\n'.join(lines)+'\n'
