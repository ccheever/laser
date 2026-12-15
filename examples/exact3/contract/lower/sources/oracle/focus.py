"""Keep reachable declarations for focused mutation runs only."""
import re

def focus(code,stem):
    # Limit the variable-cost Pilot and C replay to this Rust file's vectors.
    lines=code.splitlines(True)
    select={'link':[], 'pages':['op: 1,'],'timers':['op: 2,','op: 3,'],'surface_signatures':['op: 4,'],
        'tools':['op: 5,'],'request':['op: 6,'],'request_messages':['op: 6,'],
        'root_names':['replay_roots'],'fetches':['pointer_ok','replay_send','replay_secrets','replay_grant','replay_expr'],
        'launch':['op: 8,','op: 9,'],'resource_args':['op: 7,','op: 8,','op: 9,'],'module_sources':['op: 10,','op: 11,']}
    include=select[stem]
    keep=[]
    active=False
    for line in lines:
        if re.match(r'pub fn test_cl_sources_[0-9]',line):
            active=True
        if active and line.startswith('  if ') and ('cl_sources_replay_' in line or 'cl_sources_packet(' in line or 'cl_sources_pointer_ok(' in line):
            if not any(k in line for k in include):continue
        keep.append(line)
    code=''.join(keep)
    code=re.sub(r'pub fn test_cl_sources_\d+\(\) -> bool:\n  facets no_gc, fuel\n  return true\n','',code)
    if stem in ['pages','timers','surface_signatures','tools','request','request_messages','module_sources','resource_args','launch']:
        codes=[int(x.split()[1][:-1]) for x in include]
        begin=code.index('  if op==6: return cl_sources_replay_request')
        end=code.index('  if not cl_sources_matches(got: dst.as_slice(), count: count',begin) if '  if not cl_sources_matches(got: dst.as_slice(), count: count' in code[begin:] else code.index('  if not cl_sources_matches(got: dst.as_slice(), count:,',begin)
        branches=re.split(r'(?=^  (?:else )?if op==\d+:|^  else:)',code[begin:end],flags=re.M)
        chosen=[v for v in branches if any(v.startswith(f'  {s}if op=={k}:') for s in ('','else ') for k in codes)]
        code=code[:begin]+''.join(chosen).replace('  else if','  if',1)+code[end:]
    code=code.replace('@export_abi\n','')
    blocks=re.split(r'(?=^(?:pub )?(?:fn|const|record) \w+)',code,flags=re.M)
    defs={}
    for b in blocks:
        m=re.match(r'(?:pub )?(?:fn|const|record) (\w+)',b)
        if m:defs[m[1]]=b
    todo=[x for x in defs if x.startswith('test_cl_')]
    used=set()
    while todo:
        n=todo.pop()
        if n in used:continue
        if n.startswith('test_cl_sources_audit_') and n!='test_cl_sources_audit_'+stem:continue
        used.add(n)
        todo.extend(set(re.findall(r'\b\w+\b',defs[n]))&defs.keys()-used)
    return ''.join(b for n,b in defs.items() if n in used)
