import subprocess
edits=[
    (1,'line_height','>=CL_WL_IMPLAUSIBLE','>CL_WL_IMPLAUSIBLE'),
    (2,'width','==100.0 and cl_wl_inset','!=100.0 and cl_wl_inset'),
    (3,'container','if grid:', 'if not grid:'),
    (4,'scroll_bound','if scroll==2 and flex.grow==2','if scroll==2 and flex.grow==1'),
    (5,'fixed_beside','<=48.0','<48.0'),
    (7,'text_width','if limit>0.0','if limit>=0.0'),
    (6,'geometry','if near!=0:', 'if near==0:'),
    (8,'own_list','if cl_wl_walk(d:, i:): return arg==0', 'if cl_wl_walk(d:, i:): return arg!=0'),
    (8,'rows','if cl_wl_kind(d:, i:)!=4: continue', 'if cl_wl_kind(d:, i:)==4: continue'),
    (13,'axis','if v==2: v=cl_wl_axis_word','if v==1: v=cl_wl_axis_word'),
    (11,'transform','if not competing or cl_wl_seen','if competing or cl_wl_seen'),
    (12,'drag','if not plain:', 'if plain:'),
    (14,'refs','o[0]=as_u8(known)','o[0]=as_u8(1-known)'),
    (15,'last','if a==0: return 0\n    return cl_wl_word', 'if a!=0: return 0\n    return cl_wl_word'),
]
def refuse(work,laser,source,raw,suite):
    names=[]
    for op,name,before,after in edits:
        assert before in source,before
        tests,_=suite(''.join(l for l in raw.splitlines(True) if l.startswith(str(op)+'\t')))
        (work/'fault.lsrk').write_text(source.replace(before,after,1)+'\n'+tests)
        p=subprocess.run([laser,'test','fault.lsrk','--pilot-fuel','200000000'],cwd=work,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(name+'.fault.log')).write_text(p.stdout)
        if p.returncode==0 or 'FAIL test_cl_wl_' not in p.stdout:
            raise RuntimeError(name+' '+p.stdout[-500:])
        names.append(name)
        print('refused',name,flush=True)
    return names
