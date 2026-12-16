"""Each clone has exactly one edit and a copy of its original witness."""
from fault import decls
import re
# use one Wasm link to avoid recompiling base's decimal tables per fault
changes=[
 ('pid','if mode==4','if mode==3','pid'),
 ('watch','environment and','environment or','effect_errors'),
 ('delete','if not found','if found','effect_errors'),
 ('response','if root!=3','if root==3','spans'),
 ('boot','if not booted','if booted','pool_boot_7'),
 ('row','if primary:','if not primary:','row_0'),
 ('resource','if id.len==0','if id.len!=0','row_0'),
 ('lease_json','if (again>>32)!=1:', 'if (again>>32)==1:', 'lease_diagnostic'),
 ('expired','>=600000','>600000','idle_0'),
 ('release','if released: return 0','if released: return 1','release'),
 ('container','i>=id.len','i>id.len','private_paths'),
 ('rank','not runtime','runtime','pool_choices'),
 ('wait','seconds!=0','seconds==0','pool_choices'),
 ('reserve','rows<2','rows<1','pool_choices'),
 ('reap','not claimed','claimed','pool_choices'),
 ('boot_failure','retried or','retried and','boot_failure'),
 ('install','if known','if not known','bundle_slots'),
 ('ticket','left<count','left<=count','ticket_end'),
 ('batch','received<expected','received>expected','exchanges'),
 ('outcome','tag==13 and','tag==13 or','reply_mismatch'),
 ('event','capture==0','capture==1','replay'),
 ('request','if bind','if not bind','private_observation'),
 ('change','lines-1>4294967295','lines-1>=4294967295','design_ends'),
 ('values','entries[p+1]>store.len','entries[p+1]>=store.len','design_ends'),
 ('fold','if tuples!=1','if tuples==1','design_private'),
 ('prepare','if tokens_same','if not tokens_same','compile_phases'),
 ('candidate','if prev==11','if prev==14','candidate'),
 ('drafts','after[j]!=key','after[j]==key','drafts'),
 ('replacement','b".edit-a"','b".edit-b"','edit'),
 ('close','if not device','if device','close'),
 ('connect','elapsed_ms>=30000','elapsed_ms>30000','host_policy'),
 ('key','random.len!=32','random.len==32','restart'),
 ('main','job[3]==4','job[3]==5','lease_scanner'),
 ('lease_json','return as_i64(at)+','return 1+as_i64(at)+','lease_space')
]

def mutants(body,data):
    parts=decls(body+'\n'+data)
    out=[body]
    out.extend(v for k,v in decls(data).items() if not k.startswith('test_'))
    for i,(fn,a,b,case) in enumerate(changes):
        name='ios_'+fn
        test='test_ios_'+case
        orig=parts[name].replace('@export_abi\n','')
        assert orig.count(a)==1 and name+'(' in parts[test],name
        copy=orig.replace(a,b)+'\n'+parts[test].replace(test,'test_ios_seed_'+str(i))
        out.append(re.sub(r'\b'+name+r'\b','ios_fault_'+str(i),copy))
    return '\n'.join(out)
