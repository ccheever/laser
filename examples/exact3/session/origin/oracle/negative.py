"""Compile single-site mutants once and require each replay to fail by name."""
import re

def negative(source,replay,run,work):
    faults=[
        ('observe','door.slot=0','door.slot=1','observer'),
        ('drained','not failed','failed','drain'),
        ('observed','not sources','sources','observer'),
        ('bind','opening.slot=0','opening.slot=token','observer'),
        ('ready','return failed','return not failed','observer'),
        ('launch','if parent:', 'if not parent:', 'start'),
        ('pump','c.epoch!=q.epoch','c.epoch==q.epoch','wrong_completion'),
        ('pump','c.payload==2','c.payload==0','start'),
        ('prepare','mode==1','mode==5','modes'),
        ('start','if module:', 'if not module:', 'modes'),
        ('wait','120000','120001','modes'),
        ('end','1000000','1000001','modes'),
        ('release','call<9','call<=9','modes'),
        ('root','if default_path:', 'if not default_path:','paths'),
        ('lookup','return 33','return 31','directory'),
        ('directory','walk.leaf=0','walk.leaf=1','walk'),
        ('read','if choice==2','if choice==1','read'),
        ('pump','if op<=2','if op<2','failed_start'),
        ('identity','return 2','return 1','paths'),
        ('manifest','return -2','return -1','paths'),
        ('path','path[0]!=47','path[0]==47','paths'),
        ('parent','return i','return 0','paths'),
        ('record','tag=20','tag=21','host'),
        ('field','width!=2','width==2','host'),
        ('range','index>1','index>=1','host'),
        ('host','row.range==0 or row.range==2','row.range==0','host46'),
        ('host','row.step<=2','row.step<2','host'),
        ('location','if size==0','if size!=0','position'),
        ('page','p.column=0','p.column=1','page'),
        ('error','line+=1','line+=2','diagnostic'),
        ('admit','op<=38','op<38','admission'),
        ('sentence','wait%1000==0: t=wait/1000','wait%1000==0: t=wait/1001','sentences'),
        ('message','restart the session','restart the process','restart')
    ]
    def declaration(code,label):
        match=re.search(r'^(?:pub )?fn '+label+r'\(.*(?:\n\t.*)*',code,re.M)
        assert match,label
        return match.group()
    trials=[]
    names=[]
    for i,(func,old,new,test) in enumerate(faults):
        original='ses_origin_'+func
        mutant='ses_origin_mut'+str(i)
        case='test_ses_origin_'+test
        failed='test_ses_origin_fault'+str(i)
        fn=declaration(replay if func=="sentence" else source,original)
        assert fn.count(old)==1,(original,old)
        trials.append(fn.replace(original+'(',mutant+'(').replace(old,new))
        body=declaration(replay,case)
        if 'ses_origin_step(' in body and func=='pump':
            helper=re.search(r'^fn ses_origin_step\(.*(?:\n\t.*)*',replay,re.M).group()
            trials.append(helper.replace('ses_origin_step',mutant+'_step').replace(original+'(',mutant+'('))
            body=body.replace('ses_origin_step',mutant+'_step')
        trials.append(body.replace(case,failed).replace(original+'(',mutant+'('))
        names.append(failed)
    import json
    (work/'faults.lsrk').write_text(source+replay+'\n'+'\n'.join(trials)+'\n')
    r=json.loads(run(laser_path(),'test','faults.lsrk','--json',negative=True))
    assert r['entry_errors']==0 and not r['fuel_exhausted'] and r['failed']==len(names),r['failures']
    assert {case['name'] for case in r['entries'][0]['tests'] if case['status']=='failed'}==set(names)
    return [{'function':row[0],'from':row[1],'to':row[2]} for row in faults]

def laser_path():
    import os
    return os.environ['LASER']
