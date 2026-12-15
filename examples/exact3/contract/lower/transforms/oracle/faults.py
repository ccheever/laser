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
    ('cl_native_typed_action','if not ident','if ident','event'),
    ('cl_module_tags_in','if cl_is_module_tag(tag)','if not cl_is_module_tag(tag)','tags'),
    ('cl_native_split_declared','if local and mount','if not local and mount','split'),
    ('cl_swipe_rows_grouped','work[2]!=1','work[2]==1','grouped'),
    ('cl_tx_open','name: b"display") and','name: b"display") or','a11y'),
    ('cl_tx_check_tree','tree.len==0: return false','tree.len==0: return true','projection'),
    ('cl_tx_attr','if not last: break','if true: break','projection'),
    ('cl_chrome_route_arm','if end<=i','if end<i','condition'),
    ('cl_expand_row_deletes','if kind!=0:', 'if false:', 'context'),
    ('cl_swipe_rows_erase','return typed and','return typed or','context'),
    ('cl_tx_render','b", "','b" "','render'),
    ('cl_tx_close','if tree[p+11]!=CL_NONE:', 'if false:', 'template'),
    ('cl_tx_render','if op==32:', 'if false:', 'render'),
    ('cl_tx_tablist','tree[p+5]==0 and cl_tx_has(data:, tree:, attrs:, node: i, name: b"role", value: b"tablist")','true','projection'),
    ('cl_native_program','op=13+kind','op=12+kind','program'),
    ('cl_a11y_merge_inputs','selected[lo]=i','selected[lo]=0','inputs'),
    ('cl_swipe_rows_inputs','mode==2','mode!=2','source'),
    ('cl_swipe_rows_visit','context!=128','context==128','visit'),
    ('cl_tx_expr_equal','if left[i]==23:', 'if false:', 'identity'),
    ('cl_chrome_loop','if expr[0]==3 and stack:', 'if false:', 'loop'),
    ('cl_chrome_vertical','if (mask&12)!=0:', 'if (mask&12)==0:', 'vertical'),
    ('cl_native_typed_names_case','not cl_text(value): return false','not cl_text(value): return true','invalid'),
    ('cl_tx_local','n!=CL_NONE and n>=6','n!=CL_NONE or n>=6','names'),
    ('cl_lower_chrome','d!=CL_NONE and cl_tx_equal(data:, left: routes[j*2+1], right: tree[p+10])','true','chrome'),
    ('cl_expand_row_deletes','if not row and (context&8)!=0: step=step|256','if true: step=step|256','rowbounds'),
    ('cl_swipe_rows_order','dst.len<count','dst.len<=count','rowbounds'),
    ('cl_tx_check_tree','start%4!=0 or start>attrs.len','start%4!=0 and start>attrs.len','ranges'),
    ('cl_native_check_command','scratch.len<json.len or tag.len<json.len','scratch.len<json.len and tag.len<json.len','command_space'),
    ('cl_expand_row_deletes','warning or kind==4','warning or kind!=4','rowbounds'),
    ('cl_swipe_rows_stray','attrs.len%4!=0 or dst.len<count','false','placement'),
    ('cl_expand_row_deletes','row and at==3','row or at==3','placement'),
    ('cl_swipe_rows_identity','offsets.len!=n+1 or offsets[n]!=terms.len','false','placement'),
    ('cl_tx_list_has','if n==CL_NONE:', 'if false:', 'names'),
    ('cl_tx_axes','b==41 and depth>0', 'b==41 and depth>=0', 'vertical'),
    ('cl_a11y_merge_mark_merged_view','dst.len<2 or frames.len<tree.len/2', 'false', 'shortframe'),
    ('cl_native_check_command','tag.len<json.len or fields.len%2!=0','tag.len<json.len and fields.len%2!=0','command_space'),
    ('cl_native_check_command','fields.len%2!=0 or nodes.len%3!=0','fields.len%2!=0 and nodes.len%3!=0','command_space'),
    ('cl_native_check_command','nodes.len%3!=0 or attrs.len%2!=0','nodes.len%3!=0 and attrs.len%2!=0','command_space'),
    ('cl_tx_style','r<=218','r<218','optical'),
    ('cl_tx_render','op==6 or op==13','false','atoms'),
    ('cl_tx_render','op==36','op!=36','atoms'),
    ('cl_tx_command_tag','if count<0','if false','decode'),
    ('cl_lower_chrome','tree[p]==3 and entry!=CL_NONE and tree[p+10]!=CL_NONE','true','chrome'),
    ('cl_tx_style','r==87','r==88','styles'),
    ('cl_tx_style','r<=202','r<202','styles'),
    ('cl_tx_style','r==233','r==232','attr'),
    ('cl_tx_agrees','d.len>=7','d.len>=8','type'),
    ('cl_tx_scalar','if ty[0]==7:', 'if false:', 'admission'),
    ('cl_native_prop_step','if schema or cl_tx_scalar(ty):','if cl_tx_scalar(ty):','admission'),
    ('cl_native_binding_error','as its package declares it','as its module declares it','admission'),
]

# Two edits intentionally allow checked u32 arithmetic to overflow.
# Require the exact Pilot value and trap status 2 in both compiled arms.
overflow_edits = {
    ('cl_tx_list_has','if n==CL_NONE:', 'if false:', 'names'): 4294967299,
    ('cl_tx_axes','b==41 and depth>0', 'b==41 and depth>=0', 'vertical'): -1,
}

def check_results(log):
    expected={edits.index(edit):value for edit,value in overflow_edits.items()}
    changed={int(i) for i in re.findall(r'FAIL test_cl_transforms_fault_(\d+)_\d+: pilot=Ok\(0\).*? 0 0.*? 0 0',log)}
    m11=edits.index(('cl_tx_style','r==233','r==232','attr'))
    assert len(set(re.findall(rf'FAIL test_cl_transforms_fault_{m11}_(\d+): pilot=Ok\(0\).*? 0 0.*? 0 0',log)))==2
    traps={}
    for line in log.splitlines():
        if 'FAIL test_cl_transforms_fault_' not in line or 'pilot=Err' not in line: continue
        match=re.search(r'FAIL (test_cl_transforms_fault_(\d+)_\d+): pilot=Err\("Trap\(Overflow .*?integer overflow: (-?\d+) outside Scalar\(U32\).*?arm1=`\1 2 0` arm2=`\1 2 0`',line)
        assert match,line
        traps[int(match[2])]=int(match[3])
    assert traps==expected,('overflow mutations',traps,expected)
    required=set(range(len(edits)))-set(expected)
    assert changed==required,('result mutations',required-changed,changed-required)
    return changed,traps

def generate(body,tests):
    defs={}
    for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*?(?=^\S|\Z)',body+'\n'+tests,re.M|re.S):
        defs[m[1]]=m[0]
    out=[]
    for i,(target,old,new,group) in enumerate(edits):
        assert defs[target].count(old)==1, (target,old)
        prefix=f'test_cl_transforms_{group}_' if group!='projection' else 'test_cl_transforms_projection'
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
            alias=(f'test_cl_transforms_fault_{i}_'+(name[len(prefix):] or '0') if name.startswith(prefix)
                   else f'cl_tx_fault_{i}_'+name)
            code=code.replace('fn '+name+'(','fn '+alias+'(')
            copied[name]=alias
            out.append(code)
            return alias
        # Clone just the batches carrying the mutant's witnesses.
        batches={'tag':0, 'schema':0, 'type':36 if target=='cl_tx_agrees' else 24,
                 'attr':24 if target=='cl_native_leftover' else 0}
        names=[n for n in defs if n.startswith(prefix)]
        if target=='cl_tx_style' and group=='attr':
            names=[n for n in names if any('b"a-b", name: b"'+attr+'"' in defs[n]
                   for attr in ('-exact-hit-slop','font-feature-settings'))]
            assert len(names)==2
        elif group in batches:
            names=[prefix+str(batches[group])]
        cases=[clone(n) for n in names]
        assert cases and all(cases),target
    return '\n'.join(out)
