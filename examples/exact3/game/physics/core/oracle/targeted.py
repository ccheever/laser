"""Run the small K counterexample first. Cache only proven refusals."""
import json
from hashlib import sha256
from pathlib import Path
from audit_inputs import common,digest,files
from join import reachable

class Trials:
    def __init__(self,run,s,compiler,pin):
        self.path=Path('oracle/targeted.json')
        self.tools=dict(**common(),laser=pin,driver=files([
            'oracle/targeted.py','oracle/regressions.py','oracle/check.py']))
        self.old=json.loads(self.path.read_text())['trials'] if self.path.exists() else {}
        self.rows={}
        self.clean=set()
        self.run,self.s,self.compiler=run,s,compiler

    def trial(self,code,entry):
        trial=self.s/'quick.lsrk'
        trial.write_text(code)
        result=self.run(self.compiler,'run',trial,'--entry',entry,negative=True).strip()
        if result.isdigit():return int(result)
        assert 'entry failed:' in result,result[:400]
        return 'trap'

    def compare(self,clean,changed,entry,fallback=None):
        key=digest([self.tools,entry,sha256(clean.encode()).hexdigest(),sha256(changed.encode()).hexdigest()])
        row=self.old.get(key)
        if row:
            assert row['result']=='trap' or isinstance(row['result'],int) and row['result']>0
            assert row['control']==0 and row['entry']==entry
        else:
            if clean not in self.clean:
                assert self.trial(clean,entry)==0
                self.clean.add(clean)
            value=self.trial(changed,entry)
            stage='laser run'
            if not value and fallback:
                value=fallback()
                stage='laser test'
            if not value:return 0
            row=dict(entry=entry,control=0,result=value,stage=stage)
        self.rows[key]=row
        return row['result']

    def mutations(self,body,vectors,suite,test):
        results=[]
        prefix,own=body.split('record PcSoftCoeffs:',1)
        for line in Path('oracle/mutations.tsv').read_text().splitlines():
            before,after,ops=line.split('\t')
            rows=[v for v in vectors if any(v.startswith(f'pc_vector(op: {op},') or
                  v.startswith(f'pc_{op}(') for op in ops.split())]
            assert rows and before in own,(ops,before)
            changed=prefix+'record PcSoftCoeffs:'+own.replace(before,after,1)
            cases='\n'+suite(rows)
            def short(code):return reachable(code+cases,['pc_replay('])
            result=self.compare(short(body),short(changed),'pc_replay',
                                lambda:test(changed,rows,True)['failed'])
            assert result,(before,ops)
            results.append([before,after,ops,result])
        return results

    def finish(self):
        self.path.write_text(json.dumps(dict(inputs=self.tools,trials=self.rows),indent=2)+'\n')
        return dict(inputs=self.tools,receipts=len(self.rows),sha256=sha256(self.path.read_bytes()).hexdigest())
