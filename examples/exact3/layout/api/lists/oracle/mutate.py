import json
import subprocess

seeds=[
    ('inline calc','deps.calc.first==0','true'),
    ('block percent','deps.percentage.second==0','true'),
    ('fixed inline','not value.fixed_inline.present','value.fixed_inline.present'),
    ('block offer','deps.available_block==0','deps.available_block!=0'),
    ('clearance','deps.clearance==0','true'),
    ('inline proof','or independent','or false'),
]

def reject(laser,folder,source):
    path=folder/'changed.lsrk'
    rejected={}
    for name,old,new in seeds:
        assert source.count(old)==1,(name,source.count(old))
        path.write_text(source.replace(old,new))
        p=subprocess.run([laser,'test',path,'--json'],text=True,stdout=subprocess.PIPE)
        result=json.loads(p.stdout)
        assert p.returncode and result['failed']>0,(name,result)
        rejected[name]=result['failed']
        print('rejected',name)
    return rejected
