"""Smaller mutation inputs. Keep each called function verbatim."""
import re

def focus(source, replay, module):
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
    private=dict(symbols=['symbols_edges','bindings'],refusals=['notice_edges'],port=['port_capacity'],actions=['window_state','read_index','end_column','action_edges','schema_failure','stack','held_invalid'],served=['path_ranges','path_merge','pointer_limit','path_edges','source','schema_failure'],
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
    return '\n'.join(data)+'\n'+body
