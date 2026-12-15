from pathlib import Path
import os,json
s=Path(os.environ['EC_DIR'])
code=(s/'cost.lsrk').read_text()+Path('oracle/private.lsrk').read_text()
for i,row in enumerate(Path('oracle/vectors.jsonl').read_text().splitlines()):
    kind,x,y=json.loads(row)
    assert kind=='median'
    code+=f'\npub fn test_ec_{i}() -> bool:\n\tvar a: FixedArray[u64, {len(x)}]=fixed_new()\n'
    for j,v in enumerate(x):
        code+=f'\ta[{j}]={v}\n'
    code+=f'\treturn ec_median(edit xs: a.as_mut_slice())=={y}\n'
(s/'replay.lsrk').write_text(code)
