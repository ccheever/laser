from pathlib import Path
import shutil,subprocess,os

def stage(w,tree,oracle,entry):
    s=(tree/'cli/src/main.rs').read_text()
    (w/'stock.rs').write_text(s[s.index("fn main()"):])
    s=entry.read_text()
    (w/'new.rs').write_text(s[s.index('use exact_cli::launch_abi'):])
    s=(oracle/'web_cases.rs').read_text()
    (w/'test_line.rs').write_text(s[s.index('    pub fn line('):s.index('\n}',s.index('    pub fn line('))])
    shutil.copy(oracle/'entry_cases.rs',w)

def compare(run,oracle,w,entry):
    stage(w,run.tree,oracle,entry)
    run.link(w/'entry_cases.rs','original')
    run.link(w/'entry_cases.rs','replacement','--cfg','adapted','-L','.','-lstatic=manual')
    return execute(w)

def execute(w):
    app=w/'app'
    app.mkdir()
    (app/'browser').write_bytes(b'')
    (app/'browser').chmod(0o711)
    env=dict(os.environ,EXACT_TOOLCHAIN_ROOT='test-root',PATH='absent::here')
    for key in ['CHROME','BAD_INSTALL','ERROR']:
        env.pop(key,None)
    count=0
    traces=set()
    def pair(args,**extra):
        nonlocal count
        replies=[]
        sub=env.copy()
        for key,value in extra.items():
            if value is None:sub.pop(key,None)
            else:sub[key]=value
        for name in ['original','replacement']:
            p=subprocess.run([w/name,*args],cwd=app,env=sub,capture_output=True,timeout=30)
            replies.append((p.returncode,p.stdout,p.stderr))
        assert replies[0]==replies[1] and 0<=replies[0][0]<=4,(args,extra,replies)
        traces.update(line.split(b' ',2)[1] for line in replies[0][1].splitlines() if line.startswith(b'install '))
        count+=1
    for args in [[],['--session'],['--static-web'],['--static-web','build','app','--out','dir'],
                 ['--static-web',b'\xfe'],['dev-preflight'],['tui'],['--dev'],['help','dev'],['--','dev'],
                 ['version'],['open',b'\xff'],['build','web','--json'],['dev','bad'],['--json','open','web','/']]:
        pair(args)
    (app/'app.contract').touch()
    for args in [['open','web','/'],['--json','open','web','/'],['studio','declare','demo'],['dev'],['dev','web'],
                 ['dev','macos'],['build'],['build','--plan'],['build','web'],['verify'],['--static-web','build','a','--out','b']]:
        for settings in [{},{'ERROR':'1'},{'EXACT_TOOLCHAIN_ROOT':None},{'BAD_INSTALL':'1','CHROME':'browser'},
                         {'CHROME':'missing'},{'CHROME':'./browser'},{'CHROME':'browser'},{'CHROME':'browser','PATH':'here:absent'}]:
            pair(args,**settings)
    assert traces=={b'WebBuild',b'Hostless',b'Browser'},traces
    return count
