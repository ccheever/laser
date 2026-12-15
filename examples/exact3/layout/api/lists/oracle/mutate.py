import json
import subprocess

seeds=[
    ('lane index','chunk+1+(index%64)*2\n\tlet item','chunk+1+(index%63)*2\n\tlet item'),
    ('lane truncation','if count>=list.count: return true','if count>0: return true'),
    ('lane detach','if a[old]==1: return old','if a[old]>=1: return old'),
    ('lane bounds','item.span>65535: return false','item.span>65536: return false'),
    ('lane snapshot key','(as_u64(node.generation)<<32)|as_u64(node.index)','as_u64(node.index)'),
    ('lane snapshot lifetime','a[slot+2]=a[slot+2]+1','a[slot+2]=a[slot+2]+2'),
    ('lane checkpoint','item_idx: as_u32(a[p])','item_idx: 0'),
    ('hash flags','(a[35]<<16)','(a[35]<<15)'),
    ('hash rare','if rare:', 'if false:'),
    ('hash mix','0x517cc1b727220a95','0x517cc1b727220a94'),
    ('full key','if a[p+6+i]!=data[i]', 'if false'),
    ('monotone id','a[2]=a[2]+1','a[2]=a[2]+2'),
    ('exhaustion','if a[2]>=0xffffffff','if false'),
    ('retain','a[p+1]=a[p+1]+1','a[p+1]=a[p+1]+2'),
    ('edge handoff','token: prior.value.incoming_break','token: prior.value.exclusions'),
    ('release','if a[p+1]!=0: return 1','if a[p+1]!=0: return 2'),
    ('token byte','if data[i]>255','if data[i]>256'),
    ('exclusion side','side: as_u32(a[p+4])','side: 0'),
    ('capacity','if size>a.len-end','if size>=a.len-end'),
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
