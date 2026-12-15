import re,subprocess
edits=[
    ('line_height','>=CL_WL_IMPLAUSIBLE','>CL_WL_IMPLAUSIBLE'),
]
def refuse(work,laser,source,tests):
    names=[]
    for name,before,after in edits:
        assert source.count(before)==1, before
        (work/'fault.lsrk').write_text(source.replace(before,after)+'\n'+tests)
        p=subprocess.run([laser,'test','fault.lsrk','--pilot-fuel','200000000'],cwd=work,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(name+'.fault.log')).write_text(p.stdout)
        if p.returncode==0 or 'FAIL test_cl_wl_' not in p.stdout:
            raise RuntimeError(name+' '+p.stdout[-500:])
        names.append(name)
    return names
