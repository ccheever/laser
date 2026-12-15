import os,resource,sys,json,subprocess
from pathlib import Path as P

def compare(work,mode,run):
    root=P(os.environ['RUST_TREE'])/'web/src'
    src=(root/'styles.rs').read_text()
    projection=(root/'projection.rs').read_text()
    def exact(s,start):
        i=s.index(start)
        return s[i:s.index('\n}',i)+2]+'\n'
    rust=work/'original.rs'
    rust.write_text(exact(projection,'pub(crate) fn escape(')+exact(src,'pub(crate) enum HtmlCss')+
                    exact(src,'pub(crate) fn html_css(')+exact(src,'fn quoted_css('))
    binary=work/'compare'
    run('rustc','--edition=2021','-O','oracle/compare.rs','-L',work,'-lstatic=webstyles','-o',binary,
        env=dict(os.environ,BINDINGS=str(work/'webstyles.rs'),REFERENCE=str(rust)))
    if mode!='bench':
        n=int(run(binary))
        assert n==3000000
        return n
    pairs=[]
    for i in range(8):
        pair={}
        sizes=set()
        for impl in (['rust','k'] if i%2 else ['k','rust']):
            p=subprocess.Popen([binary,impl],stdout=subprocess.PIPE)
            _,status,rss=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert not status
            ns,size=map(int,p.stdout.read().split())
            sizes.add(size)
            pair[impl]=dict(ns=ns,peak_rss=rss.ru_maxrss)
        assert len(sizes)==1
        if i: pairs.append(pair)
    result=dict(workload='HTML attribute',iterations=80000,bytes=sizes.pop(),samples=pairs,
                rss_unit='bytes' if sys.platform=='darwin' else 'KiB')
    print(json.dumps(result))
    P('baseline.json').write_text(json.dumps(result,indent=2)+'\n')

def seed_cases(work,run):
    # Feed the exact seed and anchor inputs and the mutated text back
    # through the three web escaping contexts, including refused edits.
    root=P(os.environ['RUST_TREE'])/'web'
    tests=(root/'src/styles_tests.rs').read_text()
    i=tests.index('pub(crate) const SEEDS:')
    j=tests.index('fn seed_css(')
    seed=work/'seed.rs'
    seed.write_text(tests[i:tests.index('\n];',i)+3]+'\n'+tests[j:tests.index('\n}',j)+2])
    binary=work/'seeds'
    run('rustc','--edition=2021','-O','oracle/seeds.rs','-o',binary,
        env=dict(os.environ,SEEDS=str(seed),REFERENCE=str(work/'original.rs')))
    keys=run(binary).splitlines()
    recorded=json.loads((root/'tests/styles-chrome.json').read_text())['cases']
    data=run(binary,*(recorded[key]['generated'] for key in keys))
    rows=set()
    for line in data.splitlines():
        tag,a,b=line.split(' ')
        rows.add((int(tag),bytes.fromhex(a).decode(),bytes.fromhex(b).decode()))
    return ''.join(json.dumps(row,ensure_ascii=False)+'\n' for row in sorted(rows)).encode()
