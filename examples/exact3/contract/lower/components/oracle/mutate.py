"""Each changed function has a private copy and an independent replay."""
import re

# Function, old source, replacement, test, optional replay helper.
seeds=[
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
