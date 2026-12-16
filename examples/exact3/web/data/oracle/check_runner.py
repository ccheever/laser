"""Regression checks for the audit runner. No test here earns port credit."""
from pathlib import Path
import json, os, subprocess, tempfile
from outcome import ARMS, attach, outcome

def controls(work):
    source='pub fn test_control() -> bool:\n\treturn true\n'
    failed={'test_report_version':2,'ok':False,'passed':0,'failed':1,
            'arms':ARMS,'entry_errors':0,
            'entries':[{'path':'case','status':'complete','error':None,
                        'tests':[{'name':'test_control','status':'failed'}]}],
            'failures':[{'test':'test_control','path':'case'}]}
    def classify(report):
        return outcome(1,json.dumps(report),source,'case')['result']
    assert classify(failed)=='refused'
    for status in ['rejected','invalidated']:
        entry=dict(failed['entries'][0],status=status)
        assert classify(dict(failed,entries=[entry]))=='build_error'
    assert classify(dict(failed,entries=[]))=='build_error'
    assert classify(dict(failed,entry_errors=1))=='build_error'
    assert classify(dict(failed,failed=0,failures=[]))=='build_error'
    link=outcome(1,'',source,'case')
    assert link['result']=='build_error'
    rows=[dict(line='1',was='1',became='2',source='return 1',result='refused')]
    attach(rows,[dict(result='SURVIVED',changes=[],passed=1),dict(link,changes=[[1,'return 2']])])
    assert rows[0]['result']=='build_error'
    deletion=dict(line='1',was='not',became='(removed)',source='if not x: return 1',result='refused')
    attach([deletion],[dict(result='SURVIVED',changes=[],passed=1),
        dict(result='refused',changes=[[1,'if x: return 1']],failed_tests=['test_control'])])
    assert deletion['failed_tests']==['test_control']
    try:
        attach([], [dict(link,changes=[])])
    except ValueError:
        pass
    else:
        raise AssertionError('accepted a failed unchanged control')
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root=Path(tmp)
        bad=root/'bad.lsrk'
        bad.write_text('pub fn test_control() -> bool:\n\treturn absent()\n')
        result=subprocess.run([os.environ['LASER'],'test',bad,'--json'],capture_output=True,text=True)
        assert result.returncode==1 and json.loads(result.stdout)['entries'][0]['status']=='rejected'
        assert outcome(result.returncode,result.stdout,bad.read_text(),bad)['result']=='build_error'
        # Exercise argument forwarding without needing the macOS SDK.
        driver=Path('oracle/clang-driver').resolve()
        env=dict(os.environ,WEB_NATIVE_CC=os.sys.executable,WEB_NATIVE_LD='sdk-ld')
        def forward(*args):
            return json.loads(subprocess.check_output([driver,'-c','import sys,json;print(json.dumps(sys.argv[1:]))',*args],env=env))
        assert forward('-fuse-ld=lld','a b')==['-fuse-ld=sdk-ld','a b']
        assert forward('--target=wasm32','-fuse-ld=lld')==['--target=wasm32','-fuse-ld=lld']
    return ['failed test','build rejection','missing entry','invalidated entry','link failure',
            'failed control','native linker arguments','wasm linker arguments']
