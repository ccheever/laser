"""Translate stock observations into direct K calls without solving them again."""
import json
from pathlib import Path


def lit(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join(f'\\x{v:02x}' for v in data)+'"'


def scene_test(scene,sites,target,answer):
    labels,keys,places={},{},{}
    def intern(table,value):
        if value is None: return 0
        return table.setdefault(json.dumps(value,sort_keys=True),len(table)+1)
    def opt(x): return x+1 if x is not None else 0
    s=f"""	var nodes: FixedArray[SesSelectNode,{len(scene)}]=fixed_new()
	var sites: FixedArray[SesSelectLocation,{len(sites)}]=fixed_new()
	var work: FixedArray[u32,2]=fixed_new()
"""
    for i,(node,parent) in enumerate(scene):
        s+=f"""	nodes[{i}]=SesSelectNode(site: {node['site']},number: {opt(node['node'])},parent: {opt(parent)},component: {opt(node.get('use_id'))},keys: {intern(keys,node.get('keys'))},label: {intern(labels,node.get('test_id'))})
"""
    for i,(site,path,span) in enumerate(sites):
        s+=f"""	sites[{i}]=SesSelectLocation(site: {site},place: {intern(places,[path,span])})
"""
    tag,value=next(iter(target.items()))
    call=f"""ses_select_target(scene: nodes.as_slice(),tag: {['test_id','node','point'].index(tag)},label: {intern(labels,target.get('test_id'))},number: {opt(target.get('node'))})"""
    if 'Err' in answer:
        assert 'authored site' in answer['Err']
        return s+f'\treturn {call}>0\n'
    result=answer['Ok']
    if 'reason' in result:
        return s+f"\treturn {call}=={dict(not_mounted=0,ambiguous=-1)[result['reason']]}\n"
    picked=result['node']
    place=result['place']
    p=intern(places,[place['file'],[place['start'],place['end']]])
    row=next(i+1 for i,(node,_) in enumerate(scene) if node==picked)
    return s+f"""	let selected={call}
	if selected!={row}: return false
	let item=nodes[as_u32(selected)-1]
	return ses_select_node(scene: nodes.as_slice(),locations: sites.as_slice(),place: {p},keys: item.keys,component: item.component,edit work: work.as_mut_slice())=={row}
"""


def splice(opened,start,end,was,replacement,before,after):
    before=before['Ok']
    s=f"""	var buf: FixedArray[u8,128]=fixed_new()
	var dst: FixedArray[u8,128]=fixed_new()
	if ses_style_open(opened: {lit(opened)},edit dst: buf.as_mut_slice())!={len(before)}: return false
	if not buf.as_slice().eq_at(0,{lit(before)}): return false
	let n=ses_style_replay(text: buf.as_slice().take({len(before)}),was: {lit(was)},replacement: {lit(replacement)},first: {start},end: {end},edit dst: dst.as_mut_slice())
"""
    if 'Err' in after:
        return s+'\treturn n==-2\n'
    result=after['Ok']
    return s+f'\treturn n=={len(result)} and dst.as_slice().eq_at(0,{lit(result)})\n'


def err(action,message,code='',detail='',fix=''):
    return f"""	var dst: FixedArray[u8,512]=fixed_new()
	if ses_studio_error(action: {action},code: {lit(code)},message: {lit(detail)},fix: {lit(fix)},edit dst: dst.as_mut_slice())!={len(message.encode())}: return false
	return dst.as_slice().eq_at(0,{lit(message)})
"""


def state(rows):
    groups={'scene':'','board':'','style':''}
    opened=False
    generation=0
    for i,(tag,*row) in enumerate(rows):
        group={'scene':'scene','replay':'style'}.get(tag,'board')
        s=f'\npub fn test_ses_selection_{tag}_{i}() -> bool:\n'
        if tag=='scene':
            s+=scene_test(*row)
        elif tag=='replay':
            s+=splice(*row)
        elif tag=='missing':
            error,n=row
            assert n==0
            s+=err(22,error['message'])
        else:
            s+='\tvar b=SesSelectBoard(generation: 0,live: 0,refreshes: 0,action: 0,editing: 0,replaying: 0,opened: 0,has_design: 0,declared: 0,configured: 0,kept: 0)\n'
            if tag=='board':
                op,bounds,said,n,delta=row
                args=bounds or {'live':0,'refreshes':0}
                action=21 if said[0]=='error' else (5 if opened else 4)
                s+=f"""	if ses_studio(edit b:,op: {6 if op=='read' else 1},replay: false,opened: {str(opened).lower()},app: true,config: true,design: false,kept: false,bounds: {str(bool(bounds)).lower()},live: {args['live']},refreshes: {args['refreshes']},generation: {generation})!={action}: return false
	if b.generation!={n}: return false
"""
                if action==4:
                    s+='\tif ses_studio_resume(edit b:,action: 4,ok: true)!=5: return false\n'
                    opened=True
                if action==21:
                    assert delta==0
                    s+=err(21,said[1]['message'])
                else:
                    if action==4:
                        s+=f"\tif b.live!={said[1]['live']} or b.refreshes!={said[1]['refreshes']}: return false\n"
                    s+=f"\treturn ses_studio_resume(edit b:,action: 5,ok: {str(said[0]=='ok').lower()})=={9 if delta else 10}\n"
            elif tag=='board_replay':
                cursor,exists,n=row
                s+=f'\tlet rank=ses_studio_replay(kinds: b"\\x01\\x01",cursor: {cursor},start: 0)\n'
                if not exists:
                    assert n==generation
                    s+='\treturn rank==0\n'
                else:
                    s+=f"""	if rank!=1: return false
	if ses_studio(edit b:,op: 6,replay: true,opened: false,app: true,config: true,design: false,kept: false,bounds: true,live: 3,refreshes: 1,generation: {generation})!=4: return false
	if ses_studio_resume(edit b:,action: 4,ok: true)!=5: return false
	return b.generation=={n} and ses_studio_resume(edit b:,action: 5,ok: true)==11
"""
            else:
                assert tag=='board_failure'
                result,n=row
                assert n==generation+1
                s+=err(26,result['message'],'"unknown"','no scenario `x`','Declare it, or read the board for the names it holds')
            generation=n
        groups[group]+=s
    return groups


if __name__=='__main__':
    for name,text in state(map(json.loads,Path('oracle/state.jsonl').read_text().splitlines())).items():
        Path('oracle',name+'_vectors.lsrk').write_text(text)
