import re

def observations(source):
    pull=source('pull_to_refresh')
    fold=source('s1_fold_host')
    symbols=pull[pull.index('const FORBIDDEN_P9_SYMBOLS:'):].split(';\n')[0]+';\n'
    markers=[]
    for text,marker in [(pull,'let res = run(&bin);'),(fold,'let res = run_on_sim(&sim, &bin);')]:
        words=re.findall(r'\.contains\("([^"]+)"\)',text.split(marker)[1])
        assert len(words)==4,words
        markers.extend(words)
    src=symbols+'fn markers()->[&\'static str;8]{['+','.join('"'+v+'"' for v in markers)+']}\n'
    data=source('list')
    seed=data.split('for (product, seed, refusal) in [')[1].split(']')[0]
    seed=re.sub(r'&(release|development),\s*','',seed)
    src+="fn seeds()->[(&'static str,&'static str);5]{["+seed+']}\n'
    src+='''fn wake(seed:&str,refusal:&str,failures:&[&str],armed:bool,stalled:bool){
        let row=json!({"closeWakeArmed":armed,"closeWakeArmedAfterStall":stalled});
    '''+data[data.index('if seed == "keeps-wake"'):].split('\n        }\n        Ok(())')[0]+'\n}\n'
    scroll=source('list/scroll_generation').split('.filter(|line| ')[1].split(')\n')[0]
    src+='fn scroll(line:&str)->bool{'+scroll+'}\n'
    engine=source('nested_paging/engine')
    src+='struct Metrics {width:f32,height:f32,baseline:f32}\n'
    src+=engine[engine.index('struct Measure;'):engine.index('#[test]')].replace('impl Platform for Measure','impl Measure')
    check=engine[engine.index('let check = |retained|'):engine.index('check(retained).unwrap();')]
    src+='fn chrome(retained:u32,rebuilt:u32)->std::result::Result<(),String>{'+check+'check(retained)}\n'
    return src
