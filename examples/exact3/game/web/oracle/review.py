"""Refuse incomplete runs and unexplained survivors of the independent audit."""
from pathlib import Path
import hashlib, os
root = Path(os.environ["CARGO_TARGET_DIR"])/"web_audit"
def rows(path):
    for line in path.read_text().splitlines()[1:]:
        yield line.split('\t')
allowed = {(name,line,before,after) for name,line,before,after,reason in
           rows(Path('mutation-survivors.tsv')) if reason.strip()}
# The reviewer also tried one loop mutation outside kmutate's sample.
manual=("reload.lsrk","87","0..<src.len","1..<src.len")
assert manual in allowed and manual[2] in Path(manual[0]).read_text().splitlines()[int(manual[1])-1]
results=['file\tsha256\tseeded\trefused\tequivalent']
total=refused=0
seen=set()
for file in sorted([*Path('.').glob('*.lsrk'),Path('oracle/format.lsrk')]):
    source=file.read_text().splitlines()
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
    digest=hashlib.sha256(file.read_bytes()).hexdigest()
    results.append(f'{file}\t{digest}\t{len(trials)}\t{count}\t{len(trials)-count}')
if allowed-seen-{manual}:
    raise SystemExit(f'Unmatched entries {allowed-seen-{manual}}')
(root/'mutation-audit.tsv').write_text('\n'.join(results)+'\n')
print(f'{total} seeded, {refused} refused, {total-refused} equivalent')
