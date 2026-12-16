"""Regression cases for the differential exit status."""
from pathlib import Path
from tempfile import TemporaryDirectory
from integration import compare

def check():
    with TemporaryDirectory() as d:
        logs=Path(d)
        a,b=(logs/(name+'.tsv') for name in ('stock','adapter'))
        control=[('exact-core-plan','lib','plan','ok'),
                 ('exact-engine-origin','lib','origin','ok'),
                 ('exact-core-plan','census','ledger','FAILED')]
        failed=dict(exit=101,failures=['ledger'])
        passed=dict(exit=0,failures=[])
        def status(left=control,right=control,results=(failed,failed)):
            return compare(logs,[left,right],results)['exit']
        assert status()==1
        a.write_bytes(b'ledger')
        b.write_bytes(b'ledger')
        assert status()==0
        assert status(control[:-1],control[:-1],(passed,passed))==0
        assert status(right=control[:-1])==1
        assert status(right=control+[('exact-core-plan','lib','new','FAILED')])==1
        assert status([],[])==1
        assert status(control[:-1],control[:-1],(passed,dict(exit=101,failures=[])))==1
        b.write_bytes(b'other ledger')
        assert status()==1

if __name__=='__main__':check()
