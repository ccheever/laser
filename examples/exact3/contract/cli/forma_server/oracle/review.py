"""Replay every surviving edit against additional boundary checks."""
import csv, hashlib, re, struct, subprocess
from pathlib import Path
from vectors import lit
from fast import wasm

def packet(fields, snapshots=0, edits=0):
    end=12+4*len(fields)
    words=[len(fields),snapshots,edits]
    for f in fields:
        end+=len(f)
        words.append(end)
    return lit(struct.pack('<'+'I'*len(words),*words)+b''.join(fields))

def tests():
    s=['pub fn test_cli_fs_journal_incomplete() -> bool:', '\tfacets fuel',
       '\tvar dst: FixedArray[u8,80]=fixed_new()',
       '\tdst[0]=7']
    for data in ['b""',packet([b'x']),packet([b'']*3),packet([b'']*5)]:
        s.append(f'\tif cli_fs_journal(s: {data},edit dst: dst.as_mut_slice())!=-2 or dst[0]!=7: return false')
    s+=['\treturn true','','pub fn test_cli_fs_stale_bounds() -> bool:', '\tfacets fuel',
        '\tvar rows: FixedArray[u32,2]=fixed_new()']
    for data,seen,cap,result in [
            ('b""',0,2,-2), (packet([],1),0,2,-2), (packet([],0,1),0,2,-2),
            (packet([b'x']),0,2,-2), (packet([]),1,2,-2), (packet([]),0,2,0),
            (packet([b'x',b'y']),1,2,0), (packet([b'']*3,1,1),0,2,1),
            (packet([b'x',b'1',b'x'],1,1),0,0,-1), (packet([b'x',b'1']),0,0,-1)]:
        s.append(f'\tif cli_fs_stale(s: {data},seen: {seen},write: true,edit stale: rows.as_mut_slice().take_mut({cap}))!={result}: return false')
    return '\n'.join(s+['\treturn true',''])+Path('oracle/bounds.lsrk').read_text()

def verify(work, primary):
    checks=tests()
    result=dict(test_sha256=hashlib.sha256(checks.encode()).hexdigest(),refused=[],equivalent=[],survived=[])
    documented=set()
    ledger=Path('mutation-survivors.tsv')
    if ledger.exists():
        for r in csv.DictReader(ledger.open(),delimiter='\t'):
            assert r['reason'].strip()
            documented.add((r['file'],r['line'],r['was'],r['became']))
    inputs=['imports']+Path('order').read_text().split()
    def run(rung,*cmd):
        return subprocess.check_output(cmd,cwd=work,text=True,stderr=subprocess.STDOUT,timeout=240 if rung==1 else 20)
    for audit in primary:
        path=Path(audit['command'].split()[-1])
        for row in csv.DictReader(path.open(),delimiter='\t'):
            if row['result']!='SURVIVED': continue
            key=tuple(row[k] for k in ('file','line','was','became'))
            file,number,was,became=key
            lines=Path(file).read_text().splitlines(keepends=True)
            at=int(number)-1
            line=lines[at]
            assert line.strip()==row['source'] and was in line,key
            # kmutate reports line numbers without column offsets. Replay
            # each candidate operator on a line containing several.
            slots=[m.start() for m in re.finditer(re.escape(was),line)]
            for start in slots:
                replacement='' if became=='(removed)' else became
                lines[at]=line[:start]+replacement+line[start+len(was):]
                src='\n'.join(''.join(lines) if name==file else Path(name).read_text() for name in inputs)
                try:
                    wasm(work,src,checks,run)
                except subprocess.CalledProcessError as error:
                    match=re.search(r'Error: (laser_test_cli_fs_\w+) status=(\d+)',error.output)
                    if not match or error.cmd[0]!='node':
                        print(error.output[-1500:])
                        raise
                    print('refused',key,match[1],match[2],flush=True)
                    result['refused'].append([*key,start,match[1],match[2]])
                    continue
                category='equivalent' if key in documented else 'survived'
                print(category,key,flush=True)
                result[category].append(key)
    assert documented==set(result['equivalent'])
    return result
