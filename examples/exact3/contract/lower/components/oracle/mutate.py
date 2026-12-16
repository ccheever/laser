"""Each changed function has a private copy and an independent replay."""
import re

# Function, old source, replacement, test, optional replay helper.
seeds=[
    ('scope','return frame','return 0','component_frames',''),
    ('params','params[4*i+1]=6','params[4*i+1]=5','component_frames',''),
    ('infer','dst[0]=ty','dst[0]=0','component_checks',''),
    ('sharing_equality','return job.status','return 0','thunk_equality',''),
    ('shapes','dst[3*i]=id','dst[3*i]=i','root_shapes',''),
    ('file_names','if i!=0: latest','if i==0: latest','file_spelling',''),
    ('sharing_reach','return distance+1','return distance','owner_chain',''),
    ('sharing_publish','return status','return 0','thunk_commits',''),
    ('sharing_dispatch','return job.action','return 0','region_commits',''),
    ('svg','if definition!=CL_NONE: count=0','if definition==CL_NONE: count=0','svg_definition',''),
    ('fold','if tag==8','if tag==7','fold_loan',''),
    ('plan_def','end-first','end','definition_range',''),
    ('plan_use','dst[5]=item.args.len','dst[5]=item.args.start','use_loan',''),
    ('named','own:,edit dst:', 'own: own.take(0),edit dst:', 'named_styles',''),
    ('measures','return row.count+1','return row.count','family_tokens',''),
    ('fonts','return font.stack+1','return font.stack','family_members',''),
    ('sharing_scope','dst[q]=hit.kind+1','dst[q]=hit.kind','scope_arms',''),
    ('document','flags=4','flags=1','fragment',''),
    ('type_table','flags=flags&6','flags=flags|6','checked_values',''),
    ('checked','visit:,scope:,want:)','visit:,scope:,want: have)','checked_values',''),
    ('forest','if root!=0','if root==0','scoped_view',''),
    ('diagnostic','if code>5','if code>=5','message',''),
    ('class_rows','ordinal: used-1','ordinal: used','class_sources',''),
    ('frame_visits','original!=id','original==id','frame_names',''),
    ('sharing_subject','return code_id','return 0','subject_guard',''),
    ('sharing_thunks','prior[i]=CL_NONE','prior[i]=0','thunk_chain',''),
    ('visits','if hidden and not derives','if hidden and derives','visit_tree',''),
    ('places','sites[p]=head','sites[p]=i','place_rows',''),
    ('vertices','flags=flags|8','flags=flags|4','vertex_inputs',''),
    ('type_ids','ids[i]=j','ids[i]=i','type_runs',''),
    ('sharing_alias','if not equal','if equal','registry_routes',''),
    ('sharing_registry','if owners[p]!=2','if owners[p]==2','registry_routes',''),
    ('sharing_route','return routes[mid*2+1]','return routes[mid*2]','registry_routes',''),
    ('sharing_owner','if depth>=48','if depth>48','registry_owner',''),
    ('sharing_receipt','state[3]=types[id]-1','state[3]=types[id]','registry_types',''),
    ('groups','let j=ids.len-i-1','let j=i','prepare_groups',''),
    ('mark','if i>=root','if i>root','prepare_groups',''),
    ('parameter','x: most','x: index','prepare_param',''),
    ('catalog','if not lexical:', 'if lexical:', 'catalog_table',''),
    ('writes','dst[n]=v','dst[n]=0','catalog_indices',''),
    ('ordered','let p=(start+order[j])*3','let p=j*3','catalog_edges',''),
    ('link','index[key]=i+1','index[key]=i','catalog_indices',''),
    ('lookup','return mid+1','return mid','directory_find',''),
    ('mapping','handles[id]=insert','handles[id]=0','directory_loans',''),
    ('member','if mode==0','if mode==1','directory_names',''),
    ('bounds','if pos!=end','if pos==end','directory_rows',''),
    ('def_name','key>=2','key>2','name_0','name'),
    ('derives','let d=most+1','let d=most+2','derive_0','derive'),
    ('contexts','(state&12)==4','(state&12)!=4','context_0','context'),
    ('declare','kind=2','kind=0','bindings',''),
    ('bodies','jobs[p]=4','jobs[p]=3','jobs',''),
    ('use','flags=3','flags=2','bindings',''),
    ('failure','code!=4','code==4','errors',''),
    ('slot','if not active','if active','jobs',''),
    ('sharing_region','jobs[p]=17','jobs[p]=18','regions',''),
    ('sharing_key','if limit==0','if limit==1','key_0','key'),
    ('literal','if family==2','if family!=2','literal_guards',''),
    ('view_reads','mask[id]=1','mask[id]=0','lexical',''),
    ('converge','if sites[i]==0','if sites[i]!=0','convergence',''),
    ('counts','counts[u]+=1','counts[u]+=2','counts_0','graph'),
    ('prune','1..<17','1..<16','prune_0','graph'),
    ('candidate','depth>63','depth>=63','depth',''),
    ('prepare_with_expanded_tier','metrics[1]=nodes','metrics[1]=0','admit_0','admit'),
    ('select','rank<2','rank<3','ambiguous',''),
    ('frames','tag>4','tag>0','view_0','view'),
    ('targets','targets[n]=i','targets[n]=n','view_extra',''),
    ('children','nodes[i]==1','nodes[i]==42','view_extra',''),
    ('split_action','return args','return 0','view_extra',''),
    ('base','acc>4294967295','acc>=4294967295','base_0',''),
    ('instances','siblings==count','siblings!=count','instances_0','instances'),
    ('project','first!=i','first==i','projection_guards',''),
    ('lifted','requests!=0','requests==0','projection',''),
    ('sharing_new','table[slot+2]+=1','table[slot+2]+=2','buckets_0','buckets'),
    ('sharing','cursor[3]+=1','cursor[3]+=2','ancestors',''),
    ('sharing_reads','kind==11','kind==1','reads_0','reads'),
    ('sharing_body','depth>48-n','depth>=48-n','cache',''),
    ('sharing_nodes','kind<2','kind<=2','order',''),
    ('results','dst[n]=id','dst[n]=0','style_0','style'),
    ('style_reads','names[name]=1','names[name]=0','style_0','style'),
    ('symbol','not derived','derived','families',''),
    ('numeric','types.len==0','types.len!=0','style_0','style'),
    ('family','usage==1','usage==2','families',''),
    ('reads','source<=4','source<4','reads',''),
    ('pure','stmts[i]>4','stmts[i]>=4','reads',''),
]

def function(source,name):
    return re.search(r'^fn '+name+r'\([^\n]*\n(?:  [^\n]*\n|\n|//[^\n]*\n)*',
                     source.replace('pub fn ','fn ')+'\n',re.M).group()

def verify(run,laser,work,source,suite):
    batch=source+'\n'+suite
    expected=[]
    for j,(key,before,after,case,helper) in enumerate(seeds):
        fn='cl_'+('' if key.startswith('sharing') else 'components_')+key
        original=function(source,fn)
        assert original.count(before)==1,(fn,before)
        unique='cl_components_injected_'+str(j)
        batch+='\n'+original.replace(before,after).replace(fn+'(',unique+'(')
        test='test_cl_components_'+case
        invoked=function(suite,test)
        if helper:
            h='cl_components_test_'+helper
            batch+='\n'+function(suite,h).replace(fn+'(',unique+'(').replace(h+'(',unique+'_vector(')
            invoked=invoked.replace(h+'(',unique+'_vector(')
        name='test_cl_components_injected_'+str(j)
        expected.append(name)
        batch+='\npub '+invoked.replace(test+'(',name+'(').replace(fn+'(',unique+'(')
    (work/'mutant.lsrk').write_text(batch)
    output=run([laser,'test','mutant.lsrk'],'faults',negative=True)
    failed=set(re.findall(r'FAIL (test_cl_components_\w+):',output))
    assert failed==set(expected),(set(expected)-failed,failed-set(expected),output[-800:])
    return [row[0] for row in seeds]
