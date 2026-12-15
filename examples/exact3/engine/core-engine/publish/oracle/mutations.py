"""Batch independent single-function edits into one three-arm build."""
import re
faults=[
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
        return re.match(r'fn [^\n]+(?:\n\t[^\n]*)+',code[start:]).group(0)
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
