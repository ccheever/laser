"""One independent mutant per entry. Clone only the path to its replay."""
import re

# Function, single edit, vector family. Production functions not on the
# path to this edit remain shared, including dependencies from the lead.
edits = [
    ('cl_is_module_tag','initial or not joined','initial or joined','tag'),
    ('cl_native_refused','if what==0 or what==CL_NONE','if what!=0 or what==CL_NONE','attr'),
    ('cl_native_leftover','if not cl_is_module_tag(tag)','if cl_is_module_tag(tag)','attr'),
    ('cl_native_typed_fits','received: false','received: true','type'),
    ('cl_native_typed_receives','received: true','received: false','type'),
    ('cl_native_typed_names_case','if cl_tx_optional(d)','if false','case'),
    ('cl_native_typed_declares_prop','return prop or','return prop and','prop'),
    ('cl_native_typed_used_extensions','if duplicate: continue','if not duplicate: continue','used'),
    ('cl_native_typed_prop_schema','depth>16','depth>=16','schema'),
    ('cl_native_typed_view_event','if action==0','if action==1','event'),
    ('cl_native_check_command','if not declared','if declared','command'),
    ('cl_tx_command_tag','if token==0: return size','if token==0: return CL_NONE','command'),
    ('cl_native_bindings','if order==0: exists=true','if false: exists=true','bindings'),
    ('cl_native_binding_error','Invalid default','Invalid defaults','bindings'),
    ('cl_tx_merge_one','if attrs[a+2]==0','if attrs[a+2]!=0','a11y'),
    ('cl_a11y_merge_message','boolean literal','boolean value','a11y'),
    ('cl_a11y_merge_needs_pass','if tree[i*12]==0','if tree[i*12]!=0','a11y'),
    ('cl_tx_check_tree','tree[0]!=13','tree[0]==13','a11y'),
    ('cl_lower_chrome','if not present: error=1','if present: error=1','chrome'),
    ('cl_chrome_message','is only valid','is never valid','chrome'),
    ('cl_swipe_rows_stray','if n==count','if n!=count','swipe'),
    ('cl_swipe_rows_parts','if del==CL_NONE: return 0','if del!=CL_NONE: return 0','swipe'),
    ('cl_swipe_rows_cells','if work.len<n: return CL_NONE','if work.len>=n: return CL_NONE','swipe'),
    ('cl_expand_row_deletes','if not row and del','if row and del','swipe'),
]

def generate(body,tests):
    defs={}
    for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*?(?=^\S|\Z)',body+'\n'+tests,re.M|re.S):
        defs[m[1]]=m[0]
    out=[]
    for i,(target,old,new,group) in enumerate(edits):
        assert defs[target].count(old)==1, (target,old)
        prefix=f'test_cl_transforms_{group}_'
        copied={}
        def clone(name):
            if name in copied: return copied[name]
            code=defs[name]
            if name==target:
                code=code.replace(old,new)
            else:
                found=False
                for child in sorted(set(re.findall(r'\b(cl_\w+)\(',code))):
                    if child==name or child not in defs: continue
                    sub=clone(child)
                    if sub:
                        code=re.sub(r'\b'+child+r'\(',sub+'(',code)
                        found=True
                if not found:
                    copied[name]=None
                    return None
            alias=(f'test_cl_transforms_fault_{i}_'+name[len(prefix):] if name.startswith(prefix)
                   else f'cl_tx_fault_{i}_'+name)
            code=code.replace('fn '+name+'(','fn '+alias+'(')
            copied[name]=alias
            out.append(code)
            return alias
        cases=[clone(n) for n in defs if n.startswith(prefix) and (group not in ('tag','type','attr','schema') or n==prefix+str({'tag':0,'type':24,'attr':0,'schema':0}[group]))]
        assert cases and all(cases),target
    return '\n'.join(out)
