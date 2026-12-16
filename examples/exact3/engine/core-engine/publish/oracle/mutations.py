"""Batch independent single-function edits into one three-arm build."""
import re
faults=[
    ('edges','keys[i]<<32','keys[i]<<31','ranges'),
    ('roots','before!=after','before==after','root_match'),
    ('finish','held[2]=visits','held[2]=0','finish'),
    ('header_order','counts[2]=n','counts[2]=0','headers'),
    ('pair_source','if cached','if not cached','source'),
    ('work','entries+base','entries','work'),
    ('node_equal','if old[i]!=fresh[i]','if false','fields'),
    ('float_equal','a>4294967295','false','fields'),
    ('put','index[lo]=row','index[lo]=found','map'),
    ('pack','words.push(as_u64(text[at+i]))','words.push(0)','map'),
    ('encode','children>4294967295','children>=4294967295','invalid_layout'),
    ('encode','or n>4294967295','or n>=4294967295','invalid_layout'),
    ('item','key:,node:true','key:,node:false','placed'),
    ('compare','matches.len<fresh.len','matches.len<=fresh.len','order'),
    ('children','dst[j]=children[at+j]','dst[j]=children[j]','decode'),
    ('text','if base_validate(s:bytes.tail(at).take(count))!=as_u64(count)','if false','decode'),
    ('text','dst[j]=bytes[at+j]','dst[j]=bytes[j]','decode'),
    ('same_edges','previous[i]!=current[i]','previous[i]==current[i]','order'),
    ('compare','matches[j]=j+1','matches[j]=j','order'),
    ('covered','leaving.len<previous.len or entering.len<next.len or counts.len<2','false','covered'),
    ('parents','held[i]>=8589934592','false','parents'),
    ('encode','roots>4294967295','false','invalid_layout'),
    ('commit','state[0]!=candidate[0] or state[1]!=candidate[1]','false','invalid_candidate'),
    ('covered','added+=1','added+=0','covered'),
    ('release','held[0]=held[1]','held[0]=0','native'),
    ('base','if last','if not last','native'),
    ('direct','not dialogs','dialogs','native'),
    ('effect','not revision','revision','native'),
    ('header_order','n>0 and ordered[n-1]==key','ordered[n]==key','headers'),
    ('ack','state[4]=0','state[4]=revision','receipt_0'),
    ('new','session==0','session==1','lifetime'),
    ('generation','generation!=0','generation==0','lifetime'),
    ('based','state[4]==0','state[4]!=0','lifetime'),
    ('stamp','bits+=2','bits+=1','lifetime'),
    ('make','if identical','if not identical','lifetime'),
    ('change','if refused','if not refused','lifetime'),
    ('prepare','state[2]+1','state[2]+2','lifetime'),
    ('commit','state[2]=candidate[2]','state[2]=0','lifetime'),
    ('drain','count<64','count<=64','queue'),
    ('fold','old!=current','old==current','generation_fold'),
    ('encode','bytes+=n','bytes+=0','layout'),
    ('shown','tables&','tables|','layout'),
    ('kept','table==entry','table!=entry','layout'),
    ('compare','matches[j]=i+1','matches[j]=i','placed'),
    ('side','return not removing','return removing','placed'),
    ('item','!=ce_publish_parent','==ce_publish_parent','placed'),
    ('parents','n>parents.len','n>=parents.len','parents'),
    ('attach','whole==0','whole!=0','pairs_31'),
    ('ce_set_row_pairs','return requested','return current','dispatch'),
    ('ce_settle','return 5','return 6','dispatch'),
    ('ce_acknowledge','return 13','return 0','dispatch'),
    ('ce_refuse','effects+=8','effects+=4','dispatch'),
    ('ce_take_revision','not flight','flight','projection'),
    ('delta','native or based','native and based','projection'),
    ('walk','not compare_text','compare_text','projection'),
    ('stage','return 3','return 1','projection'),
    ('freeze','effects+=16','effects+=8','freeze'),
]
def generate(code):
    def body(name):
        start=code.index('fn '+name+'(')
        return re.match(r'fn [^\n]+(?:\n+\t[^\n]*)+',code[start:]).group(0)
    code+='\n\n'
    packet=code.split('@export_abi\nfn test_ce_')[0]
    names=[]
    for i,(fn,a,b,test) in enumerate(faults):
        name=fn if fn.startswith('ce_') else 'ce_publish_'+fn
        original=body(name)
        assert a in original
        mutated=f'ce_publish_mut_{i}'
        packet+='\n'+original.replace(a,b,1).replace(name+'(',mutated+'(',1)+'\n'
        case='test_ce_publish_'+test
        label=f'test_ce_publish_mut_{i}'
        check=body(case)
        assert name+'(' in check,name
        packet+='\n@export_abi\n'+check.replace(case+'(',label+'(').replace(name+'(',mutated+'(')+'\n'
        names.append(label)
    return packet,names

def allocation_probes(source):
    """Substitute a failed event or removal push, retaining the exact failure branches."""
    probes=[]
    for name,call,arena in [('put','index.push(row)','index'),('pack','words.push(meta[i])','words')]:
        start=source.index('fn ce_publish_'+name+'(')
        fn=re.match(r'fn [^\n]+(?:\n\t[^\n]*)+',source[start:]).group(0)
        assert call in fn
        # The removal loop follows the ten-word header. Refuse its
        # first append, preserving the original handler at that site.
        prefix,tail=fn.rsplit(call,1)
        limit='0' if name=='put' else '10'
        body=prefix+'('+arena+'.len!='+limit+' and '+call+')'+tail
        probes.append(body.replace('ce_publish_'+name+'(','ce_publish_oom_'+name+'(',1))
    # Inject an out-of-range read from the visit provider, retaining
    # the installed caller's response to the zero result.
    start=source.index('fn ce_publish_visits(')
    visits=source[start:source.index('\n\n',start)]
    assert 'ce_visit_read(loan:,position:i,' in visits
    probes.append(visits.replace('ce_publish_visits(', 'ce_publish_bad_visit(')
                  .replace('ce_visit_read(loan:,position:i,','ce_visit_read(loan:,position:loan.count,'))
    start=source.index('fn ce_publish_collect(')
    collect=source[start:source.index('\n\n',start)]
    probes.append(collect.replace('ce_publish_collect(', 'ce_publish_oom_collect(')
                  .replace('ce_publish_put(', 'ce_publish_oom_put(',1))
    # Observe entry to packing. The shared handle store independently
    # refuses the 65th row, after packing may already have allocated.
    fields=source[source.index('owner CePublishQueue:'):source.index('\n\n',source.index('owner CePublishQueue:'))]
    start=source.index('\n\tfn retain(meta:')
    retain=source[start:source.index('\n\n',start)]
    probes.append(fields.replace('CePublishQueue:', 'CePublishProbe:')+
        '\n\tattempts: u32=0\n'+retain.replace('let start=words.len','attempts+=1\n\t\tlet start=words.len')+
        '\n\n\tfn packed() -> u32:\n\t\treturn attempts')
    return '\n\n'+'\n\n'.join(probes)+'\n'
