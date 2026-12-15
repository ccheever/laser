"""One changed parser per seed, sharing unchanged functions in a Wasm build.

Copy only the changed function and its callers. Each export receives
the same, unchanged ABI frames. Require an observable value difference.
"""
from pathlib import Path
import os,re,subprocess
seeds=[
    ('redirect_wrap','cs_decl_fields','if value>4294967295:', 'if false:'),
    ('redirect_zero','cs_decl_fields','if value>4294967295: a[root+6]=CS_NONE','if value>4294967295: a[root+6]=0'),
    ('property_frame','cs_decl_property_line','if not after: return cs_decl_bad','if false: return cs_decl_bad'),
    ('state_type','cs_decl_binding','a[root+6]=ty','a[root+6]=CS_NONE'),
    ('persist','cs_decl_binding','a[root+7]=persist','a[root+7]=CS_NONE'),
    ('provision','cs_decl_more_binding','a[binding+4]=value','a[binding+4]=CS_NONE'),
    ('slot','cs_decl_section','a[root+7]=1','a[root+7]=0'),
    ('scope','cs_decl_more_component','a[root+26]=i','a[root+26]=start'),
    ('member_hidden','cs_decl_section','hidden=start','hidden=CS_NONE'),
    ('command','cs_p_collection_write','a[root+6]=op','a[root+6]=CS_NONE'),
    ('order','cs_decl_order','a[root+10]=desc','a[root+10]=CS_NONE'),
    ('authority','cs_p_collection','a[root+15]=authority','a[root+15]=CS_NONE'),
    ('keys','cs_decl_lookup','a[call+4]=second','a[call+4]=first'),
    ('param_kind','cs_decl_param','a[param+9]=hi','a[param+9]=lo'),
    ('param_default','cs_decl_param','a[param+5]=value','a[param+5]=name'),
    ('type_bound','cs_decl_positive','v=v*10+d','v=v*9+d'),
    ('type_action','cs_p_type_expr','a[base+1]=6','a[base+1]=2'),
    ('type_depth','cs_p_type_expr','height>128','height>129'),
    ('schedule','cs_p_mutation','a[root+5]=2','a[root+5]=1'),
    ('page_limit','cs_decl_pages','a[root+9]=maximum','a[root+9]=0'),
    ('keep','cs_decl_more_resource','a[root+12]=1','a[root+12]=0'),
    ('task','cs_decl_more_task','a[root+4]=kind','a[root+4]=CS_NONE'),
    ('trigger','cs_p_gate','a[gate+4]=value','a[gate+4]=CS_NONE'),
    ('ended','cs_p_sequence','a[root+8]=ended','a[root+8]=CS_NONE'),
    ('consequence','cs_p_tool','a[root+4]=consequence','a[root+4]=CS_NONE'),
    ('tool_binding','cs_p_tool','a[binding+6]=clause','a[binding+6]=name'),
    ('source_profile','cs_p_source_decl','a[root+5]=1','a[root+5]=0'),
    ('source_word','cs_decl_source_line','tag=1','tag=2'),
    ('property_old','cs_decl_predicate','a[test+1]=2','a[test+1]=3'),
    ('property_sign','cs_decl_number','high ^ 2147483648','high ^ 0'),
    ('path','cs_decl_pattern','a[pos]=58','a[pos]=59'),
    ('query','cs_decl_query_params','a[param+6]=1','a[param+6]=0'),
    ('literal','cs_decl_default','a[pos]=45','a[pos]=43'),
    ('guard','cs_decl_guard','a[guard+4]=target','a[guard+4]=at'),
    ('redirect','cs_decl_redirect','a[redirect+6]=302','a[redirect+6]=301'),
    ('route_parent','cs_decl_route','a[route+5]=a[parent+17]','a[route+5]=CS_NONE'),
    ('screen','cs_decl_route','a[route+10]=screen','a[route+10]=name'),
]
root=Path(__file__).parent
text=Path('joined.lsrk').read_text()
heads=list(re.finditer(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+)',text))
units={h[1]:text[h.start():heads[i+1].start() if i+1<len(heads) else len(text)] for i,h in enumerate(heads)}
calls={name:set(re.findall(r'\b(cs_\w+)\(',body))-{name} for name,body in units.items()}
out=[text]
exports=[]
for label,fn,old,new in seeds:
    assert old in units[fn],label
    renamed={fn}
    while True:
        other={k for k,v in calls.items() if v&renamed}-renamed
        if not other:break
        renamed.update(other)
    assert 'cs_decl_parse' in renamed
    exports.append('laser_'+label+'_cs_decl_parse')
    pattern=re.compile(r'\b('+'|'.join(sorted(renamed))+r')\(')
    for k in sorted(renamed):
        body=units[k]
        if k==fn: body=body.replace(old,new)
        out.append(pattern.sub(lambda m:label+'_'+m[0],body))
Path('negative.lsrk').write_text('\n'.join(out))
cmd=[os.environ['LASER'],'build','negative.lsrk','--dev','--target=wasm32']
for e in exports+['laser_cs_decl_parse','laser_cs_decl_clause']:cmd.extend(['--wasm-export',e])
with open('negative.log','w') as log:
    subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT,check=True)
probe=['node',root/'wasm.js','negative.wasm']
subprocess.run(probe,check=True)
refused=0
for name in exports:
    r=subprocess.run(probe+[name],capture_output=True,text=True,timeout=60)
    if r.returncode and 'AssertionError' in r.stderr:
        refused+=1
    else:
        print(name,'survived or errored',r.stderr[:300],flush=True)
print('Semantic mutations refused',refused,'of',len(seeds))
assert refused==len(seeds)
