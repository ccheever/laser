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
    private=dict(envelope=[],job=['job'],reports=['reports'],assembly=['assembly_rows','record_rows'],metrics=['column_rows','scale_rows','style_rows','token_rows'],selection=['attribute'],field_facts=['fields'],document_view=['document'],loans=['loans','lookup_bounds'],arguments=['write_visits','instruction','coerce'],margin=['margin_source'],session=['mode_rows','fn_rows','publish_rows','margin_rows','class_rows'],bodies=['typed_rows'],symbols=['symbols_edges','bindings'],refusals=['notice_edges'],port=['port_capacity'],actions=['window_state','read_index','end_column','action_edges','schema_failure','stack','held_invalid'],served=['path_ranges','path_merge','pointer_limit','path_edges','source','schema_failure'],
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
    if "ClOriginJob" in used: used.update(["ClCollectionOrigin","ClOriginState","CtFileLease"])
    if "ClMessage" in used: used.add("ClDiagnostic")
    if "ClCheckedJob" in used: used.update(["ClJob","ClTyping"])
    if "plan_open" in used: used.update("PlanHeader PlanCodeError PlanError PlanTable".split())
    if "plan_asm_new" in used: used.update(["PlanAsm","PlanCode"])
    if "cl_admit_pending" in used: used.add("PlanCode")
    if "cl_admit_bindings" in used:
        used.update("PlanText PlanBytes PlanCode PlanTable PlanRange PlanBindingsRow PlanBindingKind PlanBuilder PlanHeader".split())
    if "ct_ty_find" in used: used.add("CtInferred")
    for line in reversed(imports):
        path, names = line.split(' import ')
        if not used.intersection(names.split(', ')): continue
        chosen = [name for name in names.split(', ') if name in used or (not path.endswith('types.lsrk"') and name.startswith(('Cl','Cs','Ks')))]
        if chosen:
            data.insert(0,path+' import '+', '.join(chosen))
    return '\n'.join(data)+'\n'+body

def plan_focus(work):
    """Compile the exact transitive Plan bodies reachable from group imports."""
    for module in ('builder', 'tables'):
        path = work/(module+'.lsrk')
        blocks = re.split(r'(?m)^(?=(?:pub )?(?:fn|const|record|sum) )',path.read_text())
        parts = {re.match(r'(?:pub )?\w+ (\w+)',s)[1]:s for s in blocks[1:]}
        prefix = f'from "{module}.lsrk" import '
        pending = []
        for name in ('admission','bindings','collections'):
            for line in (work/(name+'.lsrk')).read_text().splitlines():
                if line.startswith(prefix):
                    pending.extend(line[len(prefix):].split(', '))
        keep = set()
        while pending:
            key = pending.pop()
            if key in keep:
                continue
            keep.add(key)
            body = re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '',parts[key])
            pending.extend(set(re.findall(r'\b\w+\b',body)) & parts.keys() - keep)
        body = ''.join(v for k,v in parts.items() if k in keep)
        used = set(re.findall(r'\b\w+\b',body))
        records=(work/'records.lsrk').read_text()
        for block in reversed(records.split('pub record ')[1:]):
            if block.split(':')[0] in used:
                used.update(re.findall(r'\bPlan\w+',block))
        imports=[]
        for line in blocks[0].splitlines():
            if line.startswith('from '):
                dep,names=line.split(' import ')
                chosen=[key for key in names.split(', ') if key in used]
                if chosen:
                    imports.append(dep+' import '+', '.join(chosen))
        path.write_text('\n'.join(imports)+'\n'+body)
