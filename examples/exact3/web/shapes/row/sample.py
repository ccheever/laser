"""Sample just the projection and check surviving edits by executing private probes."""
import hashlib
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
from test_report import checked


def probe(source, case, lines, directory):
    # Force one fallible allocation to fail in both the control and mutant.
    # Keep the entire branch, in particular the return value under test.
    pressure={17:'dst.push(69)',36:'path.push(root)',51:'dst.push(44)',55:'dst.push(93)',
              83:'web_shapes_append(edit dst:, s: b"S\\x00\\x00\\x00\\x00")'}
    if case in pressure:
        fail=pressure[case]
        assert source.count(fail)==1
        source=source.replace(fail,'false')
        index=1 if case==17 else 106
        paths,raw,_,_=lines[index].split('\t')
        words=paths.split(',')
        setup=''.join(f'\ta[{i}]={n}\n' for i,n in enumerate(words))
        data=''.join('\\x%02x'%x for x in bytes.fromhex(raw))
        source+=f"""
pub fn test_forced_failure() -> bool:
	facets fuel
	var d: FixedArray[u8,2048]=fixed_new()
	var a: FixedArray[u32,{len(words)}]=fixed_new()
{setup}	return web_shapes_project(paths: a.as_slice(), data: b"{data}", edit d: d.as_mut_slice())== -4
"""
    elif case==111:
        # Exercise the reader handoff with inconsistent status/offsets.
        guard=source.splitlines()[case-1].strip().replace('reader.error.tag','tag').replace('reader.pos','pos').replace('wire.len','size')
        source+=f"""
fn web_shapes_reader_guard(tag,pos,size:u32) -> i64:
	facets fuel
	{guard}
	return 0
pub fn test_cursor() -> bool:
	facets fuel
	if web_shapes_reader_guard(tag: 10, pos: 9, size: 10)!= -2: return false
	if web_shapes_reader_guard(tag: 17, pos: 8, size: 10)!= -2: return false
	return web_shapes_reader_guard(tag: 17, pos: 11, size: 10)== -2
"""
    else:
        assert case==42
        source+='\n'+Path(__file__).with_name('private.lsrk').read_text()
    path=directory/'probe.lsrk'
    path.write_text(source)
    result=subprocess.run([os.environ['LASER'],'test',path,'--json','--native-timeout-ms','3600000',
                           '--pilot-fuel','200000000'],stdout=subprocess.PIPE)
    tests=checked(json.loads(result.stdout),path)
    assert tests['ok']==(result.returncode==0)
    return tests


def audit(here,dest):
    sample=here/'project.lsrk.tsv'
    manifest=here/'inputs.json'
    names=['project.lsrk','cases.tsv','project.mjs']
    def digest(name):
        return hashlib.sha256((here/name).read_bytes()).hexdigest()
    hashes={n:digest(n) for n in names}
    for name in ('records.lsrk','values.lsrk'):
        hashes[name]=hashlib.sha256((dest/name).read_bytes()).hexdigest()
    old=json.loads(manifest.read_text()) if manifest.exists() else {}
    if old.get('inputs')!=hashes or not sample.exists() or old.get('sample')!=digest(sample.name):
        base=dest/'sweep'
        base.mkdir(exist_ok=True)
        for n in names+['records.lsrk','values.lsrk']:
            shutil.copy(dest/n,base)
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; "$LASER" build project.lsrk --target=wasm32 --release --lean -o project.wasm && node project.mjs project.wasm'
        proc=subprocess.run(['kmutate',base/'project.lsrk','--root',base,'--seed','41','--max','40','--jobs','2','--timeout','180',
                             '--out',dest/sample.name,'--fast',command,'--run',
                             'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                             'test -f project.wasm && node project.mjs project.wasm'])
        assert proc.returncode in (0,1)
        shutil.copy(dest/sample.name,here)
        manifest.write_text(json.dumps(dict(compiler=os.environ['K_PIN'],inputs=hashes,sample=digest(sample.name)),indent=2)+'\n')
    data=(here/'cases.tsv').read_text().splitlines()
    source=(here/'project.lsrk').read_text()
    with sample.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))
    assert len(rows)==40
    caught=[]
    clean=set()
    for row in rows:
        case=int(row['line'])
        lines=source.splitlines(keepends=True)
        original=lines[case-1]
        assert row['source']==original.strip()
        if row['result']=='refused': continue
        assert row['result']=='SURVIVED'
        if case not in clean:
            assert probe(source,case,data,dest)['ok']
            clean.add(case)
        token=re.escape(row['was'])
        if row['was'].isalpha(): token=r'(?<![a-z_])'+token+r'(?![a-z_])'
        positions=list(re.finditer(token,original))
        assert positions
        for m in positions:
            lines[case-1]=original[:m.start()]+row['became']+original[m.end():]
            assert probe(''.join(lines),case,data,dest)['failed']>0
        caught.append([case,row['was'],row['became']])
    return dict(sampled=len(rows),refused=len(rows)-len(caught),supplemental=caught)
