"""Isolate seeded edits with private names and require a failed test per edit."""
import re

FAULTS = [
    ('region','owners==regions','owners!=regions'),
    ('region','spans==regions','spans!=regions'),
    ('owner','if owner==CL_NONE: owner=tagged','if owner!=CL_NONE: owner=tagged'),
    ('owner','end==CL_NONE: end=span\n  row','end!=CL_NONE: end=span\n  row'),
    ('capture','if tag!=4: mask+=2','if tag==4: mask+=2'),
    ('capture','if mapped: return 2','if mapped: return 1'),
    ('capture','return tag!=0','return tag==0'),
    ('capture','return capture_uses','return not capture_uses'),
    ('origin','if tag!=4: return CL_NONE','if tag!=3: return CL_NONE'),
    ('origin','part: b"class:"','part: b"Class:"'),
    ('body','parent+=base','parent+=0'),
    ('body','if not capture: span=CL_NONE','if capture: span=CL_NONE'),
    ('declared','part: b"#else"','part: b"#Else"'),
    ('declared','name[j]==64','name[j]==33'),
    ('declared','b: b"empty"','b: b"EMPTY"'),
    ('styles','id>=256: continue','id>256: continue'),
    ('node','dst[2]=instance','dst[2]=parent'),
    ('bindings','if not handlers: break','if handlers: break'),
    ('bindings','if not literal_props and','if literal_props and'),
    ('bindings','dst[slot+3]=span','dst[slot+3]=0'),
    ('choices','choice[1]=1','choice[1]=0'),
    ('choices','candidates[0]=span','candidates[0]=0'),
    ('choices','value: yes.len','value: 0'),
    ('choices','inputs[0]=condition','inputs[0]=0'),
    ('result_tree','f64_from_bits(bits)==u32_to_f64(value)','f64_from_bits(bits)!=u32_to_f64(value)'),
    ('result_tree','if first!=CL_NONE: return (as_u64(first)','if first==CL_NONE: return (as_u64(first)'),
    ('index','index[slot]=i','index[slot]=0'),
    ('pending','if phase==3: return 5','if phase==3: return 4'),
    ('pending','if completed<pending: return 2','if completed<=pending: return 2'),
    ('lazy','if cursor<=candidates','if cursor<candidates'),
    ('lazy','return kind==1 and origin==0','return kind==0 and origin==0'),
    ('arms','if shape[0]!=1','if shape[0]==1'),
    ('arms','if bindings[p+2]!=bindings[at+2] or bindings[p+3]!=bindings[at+3]','if bindings[p+2]!=bindings[at+2]'),
    ('arms','if conflicts[i*2]==1','if conflicts[i*2]==0'),
    ('arms','name==a or name==b','name==a and name==b'),
    ('arms','if id==116 or id==61','if id==116 or id==60'),
    ('arms','if ch==95: ch=45','if ch==95: ch=46'),
    ('arms','info[2]=offset','info[2]=0'),
    ('arms','if shape[5]==20: info[4]','if shape[5]!=20: info[4]'),
    ('arms','code.read_u64_le(pos+1)!=bits','false'),
    ('arms','if otherwise!=pos: return 0','if otherwise==pos: return 0'),
    ('arms','if end!=pos or pos>=code.len','if end==pos or pos>=code.len'),
    ('arms','dst[4]=CL_SITES_EQ','dst[4]=CL_SITES_NOT'),
    ('arms','if inverted: one=17','if inverted: one=31'),
    ('arms','dst[20]=33','dst[20]=32'),
    ('arms','shape[2]!=11','shape[2]!=12'),
    ('arms','shape[5]!=20','shape[5]!=19'),
    ('arms','shape[8]!=20','shape[8]!=12'),
    ('arm_limits','shape[3]==CL_NONE or shape[4]==CL_NONE','shape[3]==CL_NONE and shape[4]==CL_NONE'),
    ('requests','if kind!=0 or literal_props','if kind!=0 and literal_props'),
    ('ranges','painted.tail(start).take(size)','painted.take(size)'),
    ('ranges','as_u64(start+size)<=available','as_u64(start+size)<available'),
    ('competition','conflicts[i*2]==1 and','conflicts[i*2]==1 or'),
    ('competition','if id==row or (gap and id==29)','if id!=row or (gap and id==29)'),
    ('gap_projection','if id!=28 or rows[1]!=29','if id!=28 and rows[1]!=29'),
    ('gap_projection','rows[1]!=29 or not cl_same','rows[1]!=29 and not cl_same'),
    ('gap_projection','if id!=28 or rows[1]!=29 or not cl_same(a: name, b: b"gap")','if false'),
    ('binary_depth','if depth<2: return 5','if depth<1: return 5'),
    ('key_spaces','if slot==CL_NONE or dst[slot]!=kind:', 'if slot==CL_NONE:'),
    ('declared','for j in 0..<name.len:', 'for j in 1..<name.len:'),
    ('body','if not cl_sites_parent_fits(base:, parent:):', 'if parent>=count or not cl_sites_parent_fits(base:, parent:):'),
    ('binding_pages','if id>65535:', 'if id>=65535:'),
    ('binding_pages','slots[key]=slot', 'slots[key]=CL_NONE'),
    ('arm_operands','next==code.len or code[next]!=CL_SITES_NEG', 'false'),
    ('arm_operands','if name[i]!=ch: return false','if name[i]!=ch: return true'),
    ('parents','return parent<=CL_NONE-base', 'return parent<CL_NONE-base'),
    ('declaration_limits','if start>text.len or size>text.len-start:', 'if start>=text.len or size>text.len-start:'),
    ('declaration_limits','if start>text.len or size>text.len-start:', 'if start>text.len or size>=text.len-start:'),
]

def variants(body,tests):
    # Duplicate only the changed function and its callers. Every mutant
    # runs on the same fixtures, with a unique entry point for attribution.
    functions=dict(re.findall(r'^((?:pub )?fn (\w+)\([^\n]+\n(?:  [^\n]*\n)+)',body+'\n'+tests,re.M))
    fns={name:code for code,name in functions.items()}
    for i,(tag,old,new) in enumerate(FAULTS):
        assert body.count(old)==1,old
        changed={name for name,code in fns.items() if old in code}
        assert len(changed)==1,old
        def add_parents():
            callers={name for name,code in fns.items() if any(re.search(r'\b'+n+r'\(',code) for n in changed)}
            changed.update(callers)
        while True:
            size=len(changed)
            add_parents()
            if size==len(changed): break
        prefix='test_cl_sites_fault'+str(i)+'_'
        def rename(name):
            if name.startswith('test_'): return prefix+name[5:]
            return name+'_fault'+str(i)
        lines=[]
        for name,code in fns.items():
            if name not in changed: continue
            if name.startswith('test_') and not re.fullmatch('test_cl_sites_'+tag+'(_[0-9]+)?',name): continue
            if tag=='arms' and name.startswith('test_'):
                # Keep the mutant small by selecting one distinguishing input.
                case=[0,2,6,10,47,46,0,45,24,0,0,17,13,0,46,45,45][i-31]
                if name!='test_cl_sites_arms_'+str(case//8*8): continue
                rows=code.splitlines()
                code='\n'.join([*rows[:2],rows[2+case%8],rows[-1],''])
            code=code.replace(old,new)
            for n in changed:
                code=re.sub(r'\b'+n+r'\(',rename(n)+'(',code)
            lines.append(code)
        assert any(prefix in line for line in lines),old
        yield prefix,'\n'.join(lines)
