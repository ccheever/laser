"""Change one error tag at a time. Only a runtime assertion counts."""
import os,subprocess,hashlib,json
from pathlib import Path

def sweep(work,body):
    private='\n'.join(Path('oracle/'+name+'.lsrk').read_text() for name in ['private','limits','seam_tests','parts_tests','round2_regressions'])
    private=private.replace('pub fn test_', '@export_abi\npub fn test_')
    count=str(private.count('@export_abi'))
    src=work/'tagged.lsrk'
    out=work/'tagged.wasm'
    def test(program):
        src.write_text(program+'\n'+private)
        subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',out],
            check=True,stdout=subprocess.DEVNULL)
        result=subprocess.run(['node','oracle/wasm.mjs',out,count],capture_output=True,text=True)
        if not result.returncode: return 'accepted'
        if 'ERR_ASSERTION' not in result.stderr: raise RuntimeError(result.stderr[-1000:])
        return 'refused'
    assert test(body)=='accepted'
    report=dict(sha256=hashlib.sha256(body.encode()).hexdigest(),private=int(count),faults=[])
    files=Path('order').read_text().splitlines()
    parts=[Path(p).read_text() for p in files]
    assert '\n'.join(parts)==body
    for i,p in enumerate(files):
        if p not in Path('round2.order').read_text().splitlines(): continue
        lines=parts[i].splitlines(keepends=True)
        for j,line in enumerate(lines):
            line=line.rstrip()
            if not line.endswith(('return -2','return -3','return -1')): continue
            # The adopt default is total. The final private -3 is unreachable.
            if p=='list.lsrk' and line.strip()=='return -3': continue
            # Exclude internal search sentinels and allocator failure.
            if p=='common.lsrk' and 'dst.len' not in line: continue
            if 'tmp.push' in line: continue
            changed=lines.copy()
            tag=line[-2:]
            replacement='-1' if tag!='-1' else '-3'
            changed[j]=line[:-2]+replacement+'\n'
            modules=parts.copy()
            modules[i]=''.join(changed)
            result=test('\n'.join(modules))
            report['faults'].append([p,j+1,tag,replacement,result])
            print(p,j+1,tag,replacement,result,flush=True)
    Path('oracle/refusal-faults.json').write_text(json.dumps(report,indent=2)+'\n')
    assert report['faults'] and all(row[-1]=='refused' for row in report['faults'])
    return len(report['faults'])

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    print(sweep(work,(work/'viewport.lsrk').read_text()))
