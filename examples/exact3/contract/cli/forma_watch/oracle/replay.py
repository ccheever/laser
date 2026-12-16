from pathlib import Path
def lit(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def names():
    lines=[]
    for i,line in enumerate(Path('oracle/names.tsv').read_text().splitlines()):
        raw,spans=line.split('\t')
        words=spans.split(',') if spans!='-' else []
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

def retention():
    import json,re
    cases=Path("oracle/retention.tsv").read_text().splitlines()
    names=json.loads(re.search(r'NAMES:&\[&str\]=&(.*);',Path("oracle/retention.rs").read_text())[1])
    data=''.join(names).encode()
    lines=['pub fn test_cli_fw_retention_replay() -> bool:',
           f'\tlet data={lit(data)}',f'\tvar ends: FixedArray[u32,{len(names)}]=fixed_new()',
           f'\tvar slots: FixedArray[u32,{4*len(names)+2}]=fixed_new()','\tvar dst: FixedArray[u32,64]=fixed_new()']
    for i in range(len(names)):
        lines.append(f'\tends[{i}]={len("".join(names[:i+1]).encode())}')
    lines.append(f'\tif cli_fw_index(data:,ends: ends.as_slice(),edit slots: slots.as_mut_slice())!={2*len(names)+1}: return false')
    for line in cases:
        raw,words,_=line.split('\t')
        words=words.split(',')
        lines.append(f'\tif cli_retention_key(data:,slots: slots.as_slice(),text: {lit(bytes.fromhex(raw))},edit dst: dst.as_mut_slice())!={len(words)}: return false')
        for i,v in enumerate(words): lines.append(f'\tif dst[{i}]!={v}: return false')
    lines.append('\treturn true')
    return '\n'.join(lines)+'\n'

def observations():
    rows=Path("oracle/observations.tsv").read_text().splitlines()
    lines=[Path("oracle/observations.lsrk").read_text()]
    for kind in ('walk','slot'):
        data=bytes(int(n) for line in rows if line.startswith(kind+'\t') for n in line.split()[1:])
        assert data
        lines.append(f"pub fn test_cli_fw_{kind}_observations() -> bool:\n\treturn cli_fw_{kind}_cases("+lit(data)+")")
    return '\n'.join(lines)+'\n'
