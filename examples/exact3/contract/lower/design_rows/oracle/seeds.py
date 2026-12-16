"""Duplicate just the path from an existing replay to one altered function."""
import re, subprocess

# The selector is the Rust case ordinal or a private K probe name.
seeds=[
    ('lend','rows_lend','owner.ticket!=ticket','false'),
    ('document','rows_document','field: 3','field: 4'),
    ('messages','rows_messages','origin: place','origin: i'),
    ('measure','rows_measure','dst[0]=id+1','dst[0]=id'),
    ('declared','rows_declared','font.stack+2','font.stack+1'),
    ('style','rows_style','return result+4294967296','return result'),
    ('lexical','rows_lexical','dst[j]=found.ty','dst[j]=0'),
    ('types','rows_types','v=dst[v]','v=0'),
    (1,'rows_plain','p.literal','0'),
    (13,'rows_font_row','b"font"','b"Font"'),
    (143,'theme_inherit_dials','flags[i]==1','flags[i]==0'),
    (23,'theme_inherit_kind','kind==5','kind==0'),
    (155,'theme_inherit','work[1]+=1','work[1]+=0'),
    (163,'theme_inherit_partition','else if mode==2','else if mode==1'),
    (164,'control_roles_note_accent','ink[0]=1','ink[0]=0'),
    (166,'control_roles_all','dst[n]=i\n','dst[n]=0\n'),
    (165,'control_roles','records[count*3]=2','records[count*3]=1'),
    (189,'control_roles','ratio<3.0','ratio<1.0'),
    (237,'rows_typing_eq','scope==other_scope','scope!=other_scope'),
    (458,'rows_stale','time!=modified','time==modified'),
    (261,'rows_fonts_of','b"font-family"','b"font"'),
    (276,'rows_expanded','target!=5','target==5'),
    (240,'rows_kept','if literal or','if false or'),
    (238,'rows_literal_ty','ty=as_u32(k)','ty=0'),
    (239,'rows_typed','return kind','return 0'),
    (425,'rows_grouped','dst[i]=dst[old]','dst[i]=count'),
    (322,'rows_occurrences','if k==4 or k==5','if k==5'),
    (426,'rows_before','if needed:\n','if not needed:\n'),
    (436,'rows_check','first: false','first: true'),
    (437,'rows_first_failing','first: true','first: false'),
    (441,'rows_reach','head[name]=i','head[name]=CL_NONE'),
    (442,'rows_left_reaches','hit[words[i]]!=0','hit[words[i]]==0'),
    (444,'rows_reached','hit[words[i]]!=0','hit[words[i]]==0'),
    ('requests','rows_refold','or profiled','or not profiled'),
    ('requests','rows_request','return 2','return 3'),
    ('requests','rows_component','target==4','target==5'),
    ('providers','rows_judge','if unread','if not unread'),
    (479,"rows_materialize","slot+1","slot+0"),
    ("font_io","rows_font_step","phase==2","phase==0"),
    ("program","rows_program","op=11","op=10"),
    ('calls','rows_calls','calls[p+2]=t.scope','calls[p+2]=0'),
    (480,'rows_identify','dst[i]=old','dst[i]=i'),
    (481,'rows_capture','if labels.len%6!=0','if labels.len%6==0'),
    (484,'rows_select','if not cl_dr_names','if cl_dr_names'),
    (513,'control_roles_note_accent','ink[1]=ratio_bits','ink[1]=0'),
    (516,'control_roles','ratio<3.0','ratio<3.0 and ratio>=0.0'),
    ('review','rows_review','if op!=2','if op==2'),
    ('service','rows_service','return 8','return 9'),
    ('snapshot','rows_snapshot','(flags&1)!=0','(flags&1)==0'),
    ('folded','rows_folded','names: roots','names: 0'),
    ('class','rows_class','part: u32=1','part: u32=2'),
    ('theme','rows_theme','mode:)','mode: 0)'),
    (479,'rows_materialize','if id==CL_NONE','if id!=CL_NONE'),
    (507,'rows_leaf_order','return 4294967296+as_u64(n)','return as_u64(n)'),
]

def generate(k,tests):
    result=[]
    for j,(test,name,before,after) in enumerate(seeds):
        target='cl_'+name
        case='test_cl_design_rows_'+str(test)
        fn=re.search(r'^(?:pub )?fn '+target+r'\(.*?(?=^\S|\Z)',k,re.M|re.S)[0]
        if name=='control_roles':
            publish=re.search(r'^fn cl_dr_publish\(.*?(?=^\S|\Z)',k,re.M|re.S)[0]
            fn=(publish+fn).replace('cl_dr_publish(',f'cl_dr_publish_fault_{j}(')
        body=re.search(r'^pub fn '+case+r'\(.*?(?=^\S|\Z)',tests,re.M|re.S)[0]
        assert fn.count(before)==1 and target+'(' in body,(j,test,name)
        changed=f'cl_dr_fault_{j}'
        result.append(fn.replace(before,after).replace(target+'(',changed+'('))
        result.append(body.replace(case+'(',f'test_cl_dr_fault_{j}(').replace(target+'(',changed+'('))
    return k+'\n'+'\n'.join(result)

def exercise(work,laser,k,tests):
    code=generate(k,tests)
    (work/'faults.lsrk').write_text(code)
    p=subprocess.run([laser,'test','faults.lsrk','--pilot-fuel','200000000'],cwd=work,
                     stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/'faults.log').write_text(p.stdout)
    failed=set(map(int,re.findall(r'FAIL test_cl_dr_fault_(\d+): pilot=Ok\(0\).* 0 0` arm2=.* 0 0`',p.stdout)))
    if not p.returncode or failed!=set(range(len(seeds))):
        print(p.stdout[-2000:])
        raise RuntimeError(f'unrefused mutations {set(range(len(seeds)))-failed}')
    return len(failed)
