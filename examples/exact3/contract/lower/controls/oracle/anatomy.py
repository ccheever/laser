"""Cross-group check of a one-slot fixture with captured ButtonSite inputs."""
from check import *
def anatomy():
    rows=[line.split('\t') for line in (here/'vectors.tsv').read_text().splitlines() if line.startswith('37\t')]
    test=(here/'anatomy.lsrk').read_text()
    for flag,name in [('01','NATIVE_PACKET'),('02','BARE_PACKET')]:
        packet=min((q for op,q,out in rows if out.startswith(flag)),key=len)
        test=test.replace(name,lit(packet))
    code='from "types.lsrk" import ClControls\n'+program()
    for name in ['parts','library','slot']:
        code+='\n'+joined(root/'anatomy'/(name+'.lsrk'))
    (work/'anatomy.lsrk').write_text(code+'\n'+test)
    result=run('anatomy',laser,'test','--json','anatomy.lsrk')
    names=re.findall(r'^pub fn (test_cl_controls_\w+)\(',test,re.M)
    print(parity_report(result,'anatomy.lsrk',names))
if __name__=='__main__': anatomy()
