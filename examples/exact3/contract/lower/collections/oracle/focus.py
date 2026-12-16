"""Smaller mutation inputs. Keep each called function verbatim."""
import re

def focus(source, replay, module):
    imports=[l for l in source.splitlines() if l.startswith("from ")]
    source="\n".join(l for l in source.splitlines() if not l.startswith("from "))
    decl=re.compile(r'(?m)^(?=(?:@export_abi\n)?(?:pub )?(?:fn |record |const ))')
    def blocks(text):
        # Start each block at the declaration, including any ABI attribute.
        text=text.replace('@export_abi\n','')
        return [s for s in decl.split(text) if s.strip()]
    fs={}
    data=[]
    for block in blocks(source+'\n'+replay):
        m=re.match(r'(?:pub )?fn (\w+)\(',block)
        if m:
            fs[m[1]]=block
        else:
            data.append(block)
    keep=set()
    private=dict(metrics=['column_rows','scale_rows','style_rows','token_rows'],selection=['attribute'],field_facts=['fields'],document_view=['document'],loans=['loans','lookup_bounds'],arguments=['write_visits','instruction','coerce'],margin=['margin_source'],session=['mode_rows','fn_rows','publish_rows','margin_rows','class_rows'],bodies=['typed_rows'],symbols=['symbols_edges','bindings'],refusals=['notice_edges'],port=['port_capacity'],actions=['window_state','read_index','end_column','action_edges','schema_failure','stack','held_invalid'],served=['path_ranges','path_merge','pointer_limit','path_edges','source','schema_failure'],
                 origin=['cancel','encode_edges'],writes=['draft_wrap','pack_ceiling','draft_growth','draft_key','write_edges','cache','schema_failure'],flow=['flow_guards','axis_values','finite_points','flow_edges','flow_boundaries','theme','nesting'],work=['trial','rescan','work_edges'])
    todo=[name for name in fs if name.startswith('test_cl_') and (name[-1].isdigit() or name[12:] in private[module])]
    while todo:
        name=todo.pop()
        if name in keep:continue
        keep.add(name)
        todo.extend(s for s in re.findall(r'\b(\w+)\(',fs[name]) if s in fs)
    body='\n'.join(block for name,block in fs.items() if name in keep)
    # Large unrelated UTF-8 property and style tables cost more than the test.
    data=[s for s in data if not s.startswith('const ') or re.search(r'\b'+s.split()[1].split(':')[0]+r'\b',body)]
    used=set(re.findall(r"\b\w+",body+"\n"+"\n".join(data)))
    if "ClCheckedJob" in used: used.update(["ClJob","ClTyping"])
    if "cl_admit_pending" in used: used.add("PlanCode")
    if "cl_admit_bindings" in used:
        used.update("PlanText PlanBytes PlanCode PlanTable PlanRange PlanBindingsRow PlanBindingKind PlanBuilder PlanHeader".split())
    if "ct_ty_find" in used: used.add("CtInferred")
    for line in reversed(imports):
        path, names = line.split(' import ')
        if not used.intersection(names.split(', ')): continue
        chosen = [name for name in names.split(', ') if name in used or name.startswith(('Cl','Cs','Ks'))]
        if chosen:
            data.insert(0,path+' import '+', '.join(chosen))
    return '\n'.join(data)+'\n'+body
