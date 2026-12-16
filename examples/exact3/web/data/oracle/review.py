"""Focused reviewer faults and executable replacements for invalid loop edits."""
import hashlib,json,os,subprocess
from pathlib import Path
from mutate import subset
from outcome import outcome

# Preserve the original syntax failures separately. A legal lower-bound
# change checks the same loop with the first iteration missing.
edits={
    'protocol': [
        ('m2','(seen&3)!=3','(seen&1)!=1'),
        ('m4','b!=10 and b!=13: break','b!=10: break'),
        ('always_refuse','if fields.len<6: return 1','if fields.len>=0: return 2'),
    ],
    'runtime': [
        ('m5','c==8233','c==8234'),
        ('m9','if start>store.len or len>store.len-start: return -3\n\t\tif i!=0',
              'if len>store.len-%start: return -3\n\t\tif i!=0'),
    ],
    'assets': [
        ('frame_count','for j in 0..<8:\n\t\t\t\tlet shift','for j in 1..<8:\n\t\t\t\tlet shift'),
        ('frame_bytes','for j in 0..<n:\n\t\t\tif not bytes.push','for j in 1..<n:\n\t\t\tif not bytes.push'),
    ],
    'entry':[('mutation_indices','for i in 0..<mutations.len:', 'for i in 1..<mutations.len:')],
    'fold':[('operand_bytes','for j in 0..<4:\n\t\t\tcode[pc','for j in 1..<4:\n\t\t\tcode[pc')],
    'selection':[('selected_names','for i in 0..<n:\n\t\tselected[i]=0','for i in 1..<n:\n\t\tselected[i]=0')],
}


def check(work,previous):
    dest=work/'review'
    dest.mkdir(exist_ok=True)
    os.environ.update(WEB_SHARED=str(Path('..').resolve()),TMPDIR=str(dest))
    path=dest/'fault.lsrk'
    def run(code):
        path.write_text(code)
        cmd=[os.environ['LASER'],'test',path,'--json','--native-timeout-ms','3600000']
        p=subprocess.run(cmd,capture_output=True,text=True)
        info=outcome(p.returncode,p.stdout,code,path)
        if info['result']=='build_error':
            (dest/'failure.log').write_text(p.stderr+p.stdout)
            raise RuntimeError('incomplete review replay for '+name)
        return info

    records={}
    for name,changes in edits.items():
        code=subset(name+'.lsrk')
        digest=hashlib.sha256(code.encode()+os.environ['K_PIN'].encode()+
                              Path(__file__).read_bytes()+Path('oracle/outcome.py').read_bytes()+
                              Path('oracle/mutate.py').read_bytes())
        for dep in sorted(Path('vendor').rglob('*.lsrk')):
            digest.update(dep.read_bytes())
        digest.update(Path('../shared/file_map.lsrk').read_bytes())
        key=digest.hexdigest()
        if previous.get(name,{}).get('sha256')==key:
            records[name]=previous[name]
        else:
            control=run(code)
            assert control['result']=='SURVIVED',control
            record=records[name]=dict(sha256=key,control_passed=control['passed'],refused={})
            for label,old,new in changes:
                assert code.count(old)==1,(name,label,code.count(old))
                result=run(code.replace(old,new))
                print(label,result,flush=True)
                assert result['result']=='refused',label
                record['refused'][label]=result['failed_tests']
        assert records[name]['control_passed'] and set(records[name]['refused'])=={r[0] for r in changes}
        (work/'review.json').write_text(json.dumps(records,indent=2)+'\n')
    return records


if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'webdata'
    previous=json.loads(Path('evidence.json').read_text())['rung2'].get('review_faults',{})
    check(work,previous)
