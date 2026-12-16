import shutil


def stage(root,w,oracle):
    src=(root/'cli/src/ops/dev.rs').read_text()
    old=src[src.index('struct IosRunner'):src.index('fn installed_for_app(')]
    ad=(oracle/'adapter/command.rs').read_text()
    sim=(oracle/'adapter/simulator.rs').read_text()
    new=ad[:ad.index('fn dev_refusal(')]+sim[:sim.index('fn stamped_bundle_id(')]
    new+=sim[sim.index('fn rank('):sim.index('fn sim_row(')]
    new+=sim[sim.index('fn select_device('):sim.index('fn resolve_simulator_noninteractive(')]
    new+=(oracle/'adapter/runners.rs').read_text()
    (w/'old_runner.rs').write_text(old)
    (w/'new_runner.rs').write_text(new)
    for name in ('runner_cases.rs','exercise.rs'):shutil.copy(oracle/name,w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'runner_cases.rs','runner_cases','-L','.','-lstatic=manual',crates=['exact_apple_tool'])
    return int(run.run(w/'runner_cases'))


def replay(oracle):
    from replay import lit
    tests=(oracle/'runner_tests.lsrk').read_text()
    def add(name,expr):
        nonlocal tests
        tests+=f'pub fn test_xcli_runner_{name}() -> bool:\n\treturn {expr}\n'
    def word(v):return lit(bytes(v))
    zero=[0]*9
    one=[0,1,1,1,0,0,0,0,91]
    log=[0,1,1,1,1,1,0,0,91]
    restart=[0,1,1,1,1,0,0,0,91]
    two=[0,2,1,2,1,1,0,1,91]
    def ios(key,task,bad,before,plan,after):
        add(key,f'xdn_ios_check(task: {task},bad: {bad},profile: {word(before)},plan: {word(plan)},want: {word(after)})')
    ios('initial',0,0,zero,[1,2,4,5,6,7,8,9,10,11,16,19],one)
    ios('reload',1,0,log,[1,5,6,7,8,9,10,11,12,13,14,15,16,19],two)
    ios('idle',1,0,zero,[19],zero)
    ios('toggle',2,0,zero,[21],zero)
    ios('start',2,0,one,[15,17,19],log)
    ios('failed',2,15,one,[15,20],restart)
    ios('off',2,0,log,[13,14,18,19],one)
    ios('off_idle',2,0,restart,[18,19],one)
    ios('stop',3,0,log,[13,14,19],restart)
    ios('none',3,0,zero,[19],zero)
    ios('passive',0,21,one,[1,22],one)
    ios('cancel',0,22,one,[1,2,3,19],one)
    ios('old',1,0,one,[1,5,6,7,8,9,10,11,12,16,19],[0,2,1,2,0,0,0,1,91])
    ios('lost',1,15,log,[1,5,6,7,8,9,10,11,12,13,14,15,20],[0,2,1,2,1,0,0,1,91])
    for op in [1,2,6,8,9,10]:
        steps=[1,2,4,5,6,7,8,9,10,11]
        after=one[:]
        if op>=8:after[1]+=1
        ios(f'abort{op}',0,op,one,steps[:steps.index(op)+1]+[20],after)
    empty=[0]*7
    built=[0,1,1,1,1,1,1]
    stopped=[0,1,1,0,1,1,1]
    again=[0,1,2,1,1,2,1]
    def mac(key,task,bad,before,steps,after,diff=True):
        add(key,f'xdn_mac_check(task: {task},bad: {bad},different: {str(diff).lower()},profile: {word(before)},plan: {word(steps)},want: {word(after)})')
    mac('launch',0,0,empty,[1,2,3,4,7,11,12],built)
    mac('inactive',1,0,empty,[12],empty)
    mac('kill',2,0,built,[14,15,12],stopped)
    mac('killed',2,0,stopped,[12],stopped)
    mac('repeat',1,0,built,[1,2,3,4,7,8,9,10,11,12],again)
    mac('same',1,0,built,[1,2,3,4,7,8,9,11,12],again,False)
    mac('revive',1,0,stopped,[1,2,3,4,7,10,11,12],again)
    mac('failure',1,2,built,[1,2,3,13],built[:6]+[0])
    mac('spawn',1,4,built,[1,2,3,4,5,6],built)
    for i,(direct,nested,parent,name,want) in enumerate([
            (False,True,'app-gen-','x',1),(False,True,'app-gen','x',0),
            (True,False,'','ExactDevHost.app.gen-',2),(True,False,'','ExactDevHost.app.gen',0),
            (True,False,'','x',0),(False,False,'app-gen-x','ExactDevHost.app.gen-x',0),
            (False,True,b'app-gen-\xff','x',0),(True,False,'',b'ExactDevHost.app.gen-\xff',0),
            (False,True,'app-xxx-','x',0),(True,False,'','ExactDevHost.app.abc-7',0)]):
        add(f'path{i}',f'xcli_mac_bundle(direct: {str(direct).lower()},nested: {str(nested).lower()},parent: {lit(parent)},name: {lit(name)})=={want}')
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('start generation','if task==0: st[1]=1','if task==1: st[1]=1','launch'),
        ('previous generation','st[2]+=1','st[2]+=2','repeat'),
        ('observe failure','if st[6]!=0: next=4','if st[6]==0: next=4','failure'),
        ('spawn failure','if ok: next=7','if not ok: next=7','spawn'),
        ('replace bundle','if st[4]!=0 and different','if st[4]!=0 or different','same'),
        ('earlier child','if st[3]!=0: next=8','if st[3]==0: next=8','repeat'),
        ('stop','if st[3]!=0: next=14','if st[3]==0: next=14','kill'),
        ('bundle parent','parent.len>=8','parent.len>8','path0'),
        ('bundle path','name.len>=21','name.len>21','path2'),
        ('utf8','base_validate(s: name)==','base_validate(s: name)!=','path7'),
        ('toggle','else if st[2]==0: next=21','else if st[2]!=0: next=21','toggle'),
        ('selected','st[2]=1','st[2]=0','initial'),
        ('carrier','else if has: next=22','else if has: next=20','passive'),
        ('cancel','else if not has: next=3','else if not has: next=4','cancel'),
        ('stamp','st[1]+=1','st[1]+=2','abort8'),
        ('logs','if st[5]!=0: return 13','if st[5]==0: return 13','off'),
        ('release','st[7]=st[3]','st[7]=0','reload'),
        ('order','if st[7]!=0: next=12','if st[7]==0: next=12','old'),
        ('pid','st[8]=pid','st[8]=0','reload'),
        ('restart','if task==2: next=17','if task==1: next=17','start'),
        ('fail stream','if ok:\\n\\t\\t\\tst[5]=1','if not ok:\\n\\t\\t\\tst[5]=1','failed')]
    return batch.refuse(run,body,tests,['runners'],[(a,b.replace('\\n\\t\\t\\t','\n\t\t\t'),c.replace('\\n\\t\\t\\t','\n\t\t\t'),'runner_'+d) for a,b,c,d in seeds],6,'dev')
