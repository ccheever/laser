# A fresh runtime failure on every check in addition to the larger
# separately reproducible kmutate campaign.
def negative(replay,source,vectors):
    changes={
        'wait': ('or not present','or present'),
        'host': ('if phase==3 and not read:', 'if phase==3 and read:'),
        'ffi': ('if status== -2: return 2','if status== -2: return 3'),
        'carrier': ('if (count&1)!=0: return -1','if (count&1)==0: return -1'),
        'launch': ('if n==0: return -11','if n==0: return -12'),
        'M9': ('sec_name(name: s.tail(pos).take(n),app: true)', 'sec_name(name: s.tail(pos).take(n),app: false)'),
        'query_names': ('if k==a and dst.eq_at(j+8,dst.tail(p+8).take(a)): return 0', 'if k==a: return 0'),
        'startup': ('if mode==1 and cached: return 1','if mode==1 and cached: return 3'),
        'view': ('if route==1: return verdict==1','if route==1: return verdict==0'),
    }
    rejected={}
    for module,(old,new) in changes.items():
        assert source.count(old)==1,(module,old)
        print('Reject mutation in',module,flush=True)
        failure=replay(source.replace(old,new),vectors,True)
        rejected[module]=failure['failed']
    return rejected
