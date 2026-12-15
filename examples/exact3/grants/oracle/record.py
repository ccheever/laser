import json,os,collections,pathlib,sys
scratch=pathlib.Path(os.environ['GR_WORK'])
def unpack(field):
    try:return bytes(field).decode()
    except UnicodeDecodeError:return {'hex':bytes(field).hex()}
cases=collections.defaultdict(list)
for line in (scratch/'inputs.jsonl').read_text().splitlines():
    case,tag,a,b,n,z=json.loads(line)
    cases[case].append([tag,unpack(a),unpack(b),n,unpack(z)])
assert "harvest::fixtures_and_seed" in cases and len(cases)>1
out=''.join(json.dumps([case,*row],ensure_ascii=True,separators=(',',':'))+'\n'
            for case in sorted(cases) for row in cases[case])
path=pathlib.Path('oracle/vectors.jsonl')
if '--record' in sys.argv:path.write_text(out)
assert path.read_text()==out,'Rust vector drift'
print(f'{len(cases)-1} Rust tests plus fixture and boundary sweep, {out.count(chr(10))} vectors')
