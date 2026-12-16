"""Isolate panics and measure max RSS, including the process and the Plan."""
import os
import platform
import subprocess

def check(work):
    exe=work/'cost_limits'
    result={}
    for case in ['E02','E11','E16']:
        statuses={}
        for side in ['stock','adapted']:
            p=subprocess.run([exe,case,side],cwd=work,stderr=subprocess.PIPE)
            assert p.returncode and b'panicked at' in p.stderr,p.stderr[:500]
            if case=='E16':
                assert b'region sites are from another plan' in p.stderr
            statuses[side]=p.returncode
        assert statuses['stock']==statuses['adapted']
        result[case]=statuses
    result['max_rss_bytes']={}
    for workload in ['names','spans']:
        sizes={'stock':[],'adapted':[]}
        for i in range(5):
            for side in list(sizes)[::1 if i%2==0 else -1]:
                with subprocess.Popen([exe,workload,side],cwd=work) as p:
                    _,status,usage=os.wait4(p.pid,0)
                    p.returncode=os.waitstatus_to_exitcode(status)
                    assert p.returncode==0
                    sizes[side].append(usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024))
        result['max_rss_bytes'][workload]=sizes
    return result
