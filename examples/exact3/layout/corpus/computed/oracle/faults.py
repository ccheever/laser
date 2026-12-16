"""Batch independent faults. Each gets its own renamed path to one witness."""
import re
from group import test

def mutations(code,tests,data):
    def case(*prefix):
        for i,row in enumerate(data):
            if row[:len(prefix)]==list(prefix): return 'test_lc_computed_'+str(i)
        raise ValueError(prefix)

    cases=[
        ('page properties','node.property_first=start','node.property_first=0','test_lc_document_pages'),
        ('page child range','row.child_count=children','row.child_count=0','test_lc_document_pages'),
        ('page link','edges[start+slot]=child','edges[start+slot]=parent','test_lc_document_pages'),
        ('page continuation','rows[p+8]=slot+1','rows[p+8]=slot','test_lc_document_pages'),
        ('page handle','handles[start+i]=as_u32(v.a)','handles[start+i]=0','test_lc_document_pages'),
        ('wide parent','state[2]=state[0]','state[2]=0','test_lc_document_wide'),
        ('precision','exponent< -19','exponent< -18',case('decimal',[1,0,4294967277])),
        ('row order','b"grid-auto-flow"','b"grid-auto-rows"',case('name',53)),
        ('units','b: b.tail(j))!=0','b: b.tail(j))==0',case('agree','25%','25px')),
        ('engine scale','scale=f64_from_bits(x[0]', 'scale=f64_from_bits(y[0]',case('agree','1000000','999995')),
        ('infinite browser','scale=f64_from_bits(x[0]', 'scale=f64_from_bits(y[0]',case('agree','-0','-2e999')),
        ('tolerance','0.000005*scale','0.000004*scale',case('agree','0','0.000005')),
        ('threshold','5568+%excess','5569+%excess',case('threshold',True)),
        ('label','b" box "','b" boxes "',case('difference')),
        ('balanced','if depth!=0: return -2','if depth!=0: return -3',case('expand','repeat(5, (a)')),
        ('repeat','if count==0: return 0','if count==1: return 0','test_lc_computed_limits'),
        ('missing','if not defined: return','if defined: return',case('browser',0,None)),
        ('flow','index==53 and base_compare','index==52 and base_compare',case('browser',53,'dense')),
        ('border','return lc_read_style(index)','return lc_read_style(index+1)','test_lc_computed_limits'),
        ('percent','f32_from_bits(bits))*100.0','f32_from_bits(bits))*10.0',case('measure',1049918177)),
        ('grid nesting','b"minmax("','b"maxmin("',case('field',49,next(r[2] for r in data if r[:2]==['field',49] and 'minmax(' in r[-1]))),
        ('signed order','if row==37:','if row==38:',case('field',37)),
        ('maximum','maximum: row==12','maximum: row==11',case('field',12)),
        ('binary','0x42c80000','0x42c00000',case('percent',29,True)),
        ('storage','b"field "','b"wrong "',case('percent',29,True)),
        ('display','b"reads "','b"shows "',case('percent',29,True)),
        ('declared','dst[at]=as_i32(depth)','dst[at]=0',case('declared')),
        ('scroll case','a: 150','a: 151',case('control',False,0)),
        ('reversal','if bits!=rtl','if bits==rtl',case('direction',0)),
        ('wrong','wrong+=1','wrong+=2',case('direction',0)),
        ('preorder','row.child_first+row.child_count-1-j','row.child_first+j','test_lc_observe_order'),
        ('zip','row: i%72','row: i%71','test_lc_observe_compare'),
        ('capacity','if row>=72: return -2','if row>72: return -2','test_lc_observe_limits'),
        ('single reader','if row>=72 or boxes','if row>=71 or boxes','test_lc_computed_single'),
        ('companion','let companion=lc_read_style(i)','let companion=lc_read_style(i+1)','test_lc_computed_batch'),
        ('priority','deferred=n','return n','test_lc_computed_failure_order'),
        ('width lookup','eq_at(0, b"width")','eq_at(0, b"clear")','test_lc_computed_limits'),
        ('declaration replace','dst[base+id]=i','dst[base+id]=0','test_lc_observe_index'),
        ('stale event','state[0]!=job or state[1]!=sequence','state[0]!=job and state[1]!=sequence','test_lc_observe_session'),
        ('split utf8','!=as_u64(lengths[i])','==as_u64(lengths[i])','test_lc_observe_text'),
        ('width declaration','kind: 5, tag: 3, a: as_i32(p)','kind: 5, tag: 2, a: as_i32(p)',case('percent',29,False)),
        ('column banks','text[i-57]=at','text[i-57]=0','test_lc_computed_columns'),
        ('truncated fr','if cursor>=f.len: return -6','if cursor>f.len: return -6','test_lc_computed_track_edges'),
        ('label utf8','as_u64(label.len) or base_validate(a)','as_u64(label.len) and base_validate(a)','test_lc_observe_limits'),
    ]
    functions={m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*(?:\n\t.*)*',code+'\n'+tests,re.M)}
    helpers='\n'.join(v for k,v in functions.items() if k.startswith('lcm_') and k not in code)
    copies=[]
    result={}
    for i,(name,old,new,root) in enumerate(cases):
        # A clone of the changed function and its callers shares every
        # unaffected callee with the unmodified positive run.
        changed={}
        checked=set()
        def clone(key):
            if key in changed: return True
            if key in checked: return False
            checked.add(key)
            body=functions[key]
            if old in body:
                body=body.replace(old,new,1)
            else:
                found=False
                for child in sorted(set(re.findall(r'\b(\w+)\(',body)) & functions.keys()-{key}):
                    if clone(child): found=True
                if not found: return False
            changed[key]=body
            return True
        assert clone(root),name
        renames={k:'lcm_fault_'+str(i)+'_'+k for k in changed}
        renames[root]='test_lc_fault_'+str(i)
        for key in sorted(changed):
            copies.append(re.sub(r'\b\w+(?=\()',lambda m:renames.get(m[0],m[0]),changed[key]))
        result[name]=dict(was=old,became=new,witness=root,entry=renames[root])
    stats=test(code+'\n'+helpers+'\n'+'\n'.join(copies),len(cases),bad=True)
    assert stats['failed']==len(cases),stats
    return dict(stats=stats,cases=result)
