"""One fault per test family. Require each family to reject its own fault."""
import re
faults={
    'hosts':('if svg[pos]!=0 or cl_svg_is_element(tag)','if svg[pos]==0 or cl_svg_is_element(tag)'),
    'membership':('if package==CL_NONE: continue','if package!=CL_NONE: continue'),
    'uses':('if rows.at(cursor).kind==1 and data[7*cursor+2]==name','if rows.at(cursor).kind==0 and data[7*cursor+2]==name'),
    'placement':('if kind==1: return 3\n  if kind==2: return 2','if kind==1: return 0\n  if kind==2: return 2'),
    'elements':('if rows.at(cursor).kind!=0: continue','if rows.at(cursor).kind==0: continue'),
    'label':('if found!=CL_NONE: return 0','if found==CL_NONE: return 0'),
    'viewport':('if kind<=4: first=1','if kind<=4: first=0'),
    'classes':('if keep==1 or attrs[p]==0','if keep==1 and attrs[p]==0'),
    'visits':('if tag==4:\n        first=0','if tag==3:\n        first=0'),
    'reach':('if child==name: continue','if child!=name: continue'),
    'style':('or id==86 or id==145','or id==87 or id==145'),
    'word':('if c>=97 and c<=122: continue','if c>97 and c<=122: continue'),
    'control':('if code==5: mask=48','if code==5: mask=16'),
    'rounds':('if result==0 or held[register]!=0','if result==1 or held[register]!=0'),
    'literal':('if named: return 0','if named: return 1'),
    'declarations':('if not cl_anatomy_part_find(marks:,name: id):', 'if cl_anatomy_part_find(marks:,name: id):'),
    'location':('if before.len!=0:', 'if before.len==0:'),
    'policy':('if native and button and corner!=CL_NONE and app!=1','if native and button and corner!=CL_NONE and app==1'),
    'ir':('if t[r+4]!=6 or t[r+8]!=6', 'if t[r+4]!=6 and t[r+8]!=6'),
    'parameter':('if hit.end==0: return 0','if hit.end!=0: return 0'),
    'written':('if kind==3 and quote!=state[7*a+5]', 'if kind==3 and quote==state[7*a+5]'),
    'provider':('or packages[writer]!=package','or packages[writer]==package'),
    'reads':('if row.ref_kind!=0: continue','if row.ref_kind==0: continue'),
    'slot':('if kind>=3: cause=kind','if kind>3: cause=kind'),
    'platform':('if kind==2 and held[facts[p+3]]==0: continue','if kind==2 and held[facts[p+3]]!=0: continue'),
    'snapshot':('if touched.len==0: selected[i]=1','if touched.len!=0: selected[i]=1'),
    'deny':('if scale and n>=2: return 4','if scale and n>2: return 4'),
}

def suite(prod, tests):
    for name,(old,new) in faults.items():
        if prod.count(old)!=1: raise ValueError(name)
        prod=prod.replace(old,new)
    return prod+tests

def rejected(log):
    failed=set(re.findall(r'FAIL test_cl_anatomy_([a-z]+)_',log))
    missing=sorted(set(faults)-failed)
    if missing: raise ValueError('surviving families '+str(missing))
    return sorted(failed)
