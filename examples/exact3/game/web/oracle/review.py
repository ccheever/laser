"""Refuse incomplete runs and unexplained survivors of the independent audit."""
from pathlib import Path
import hashlib, os, sys
root = Path(os.environ["CARGO_TARGET_DIR"])/"web_audit"
def rows(path):
    for line in path.read_text().splitlines()[1:]:
        yield line.split('\t')
allowed = {(name,line,before,after) for name,line,before,after,reason in
           rows(Path('mutation-survivors.tsv')) if reason.strip()}
# The reviewer also tried one loop mutation outside kmutate's sample.
manual=("reload.lsrk","87","0..<src.len","1..<src.len")
assert manual in allowed and manual[2] in Path(manual[0]).read_text().splitlines()[int(manual[1])-1]
results=['file\tsha256\tseeded\trefused\tequivalent\tcompiler']
cached={r[0]:r for r in rows(Path('mutation-audit.tsv'))}
refresh=set(sys.argv[1:])
total=refused=0
seen=set()
for file in sorted([*Path('.').glob('*.lsrk'),Path('oracle/format.lsrk')]):
    source=file.read_text().splitlines()
    if file.name=='rows.lsrk':
        assert not any('fn ' in line or '=' in line for line in source)
        continue
    digest=hashlib.sha256(file.read_bytes()).hexdigest()
    if refresh and str(file) not in refresh:
        row=cached[str(file)]
        assert digest==row[1] and len(row[5])==40
        total+=int(row[2])
        refused+=int(row[3])
        proofs={k for k in allowed if k[0]==str(file) and k!=manual}
        assert int(row[4])==len(proofs)
        seen.update(proofs)
        results.append('\t'.join(row))
        continue
    trials=list(rows(root/(str(file)+'.tsv')))
    if len(trials)!=(20 if file.name=='stamp.lsrk' else 40):
        raise SystemExit(f'Incomplete trials for {file}')
    count=0
    for name,line,_,before,after,status,elapsed,body in trials:
        if name!=str(file) or source[int(line)-1].strip()!=body:
            raise SystemExit(f'Stale source at {file} {line}')
        if status=='refused':
            count+=1
        else:
            key=(name,line,before,after)
            if status!='SURVIVED' or key not in allowed:
                raise SystemExit(f'{status} {key}')
            seen.add(key)
    refused+=count
    total+=len(trials)
    pin=os.environ['K_PIN']
    results.append(f'{file}\t{digest}\t{len(trials)}\t{count}\t{len(trials)-count}\t{pin}')
if allowed-seen-{manual}:
    raise SystemExit(f'Unmatched entries {allowed-seen-{manual}}')
(root/'mutation-audit.tsv').write_text('\n'.join(results)+'\n')
print(f'{total} seeded, {refused} refused, {total-refused} equivalent')
