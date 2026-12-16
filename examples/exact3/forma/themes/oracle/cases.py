"""Compare every public import call. The original suites run separately with timing enabled."""
import hashlib
import re
import subprocess
from pathlib import Path

def wrapped(folder,stem):
    text=(folder/'forma/tests/it'/(stem+'.rs')).read_text()
    cases=re.findall(r'(?m)^#\[test\]\s+fn (\w+)\(\)',text)
    assert cases and len(cases)==text.count('#[test]')
    text=text.replace('#[test]','')
    if stem=='scale_css':
        # For the additional transcript, observe each distinct size once.
        # The original release suites time the entire adaptive batches.
        start=text.index('    let batch = |')
        stop=text.index('\n}',start)
        text=text[:start]+'    run(&make(n)); run(&make(4*n));'+text[stop:]
        text=text.replace('marks_of(', 'watch_marks(').replace('css_read(', 'watch_read(').replace('css_blocks(', 'watch_blocks(')
        text+='''
fn watch_marks(s:&str,ops:&[Op],v:&exact_forma::Vocab)->Option<(Vec<exact_forma::import::DialChange>,Vec<exact_forma::import::Pin>)>{
    let a=marks_of(s,ops,v);
    println!("call\\tmarks_of\\t{:?}",(s,ops,v,&a));a
}
fn watch_read(s:&str)->(Vec<exact_forma::import::Block>,Vec<exact_forma::import::Deep>){
    let a=css_read(s);
    println!("call\\tcss_read\\t{:?}",(s,&a));a
}
fn watch_blocks(s:&str)->Vec<exact_forma::import::Block>{
    let a=css_blocks(s);
    println!("call\\tcss_blocks\\t{:?}",(s,&a));a
}
'''
    wrappers=[]
    for module,entry,arg,with_vocab in (
        ('astryx','import','str',True),('shadcn','import','str',True),
        ('dtcg','import','[(String,String)]',False),
        ('tailwind','import_with','str',True),('tailwind','import','str',False)):
        target=module+'::'+entry
        if target+'(' not in text:continue
        wrapper='observe_'+module+'_'+entry
        text=text.replace(target+'(',wrapper+'(')
        signature=',v:&exact_forma::Vocab' if with_vocab else ''
        suffix=',v' if with_vocab else ''
        wrappers.append(f'''
fn {wrapper}(source:&{arg},prefix:&str,d:&exact_forma::Design{signature})->Result<exact_forma::import::Import,Vec<exact_forma::Diagnostic>>{{
    let answer=exact_forma::import::{target}(source,prefix,d{suffix});
    println!("call\\t{target}\\t{{:?}}",(source,prefix,d{suffix},&answer));answer
}}
''')
    body='mod '+stem+' {\n'+text+'\n'.join(wrappers)
    body+='\npub fn run(){\n'+''.join(f'println!("case\\t{stem}::{key}");{key}();\n' for key in cases)+'}}\n'
    return body,[stem+'::'+name for name in cases]

def compare(c,stock,stems=('import','scale_css'),wrap=wrapped,group='theme'):
    counts={};digest=hashlib.sha256()
    path=c.work/(group+'-calls.txt')
    example=group+'_cases'
    for folder in [stock,c.work/'integrated']:
        code='#[path="../../tests/it/common.rs"] mod common;\n'
        names=[]
        for stem in stems:
            body,keys=wrap(folder,stem)
            code+=body
            names.extend(keys)
        code+='fn main(){'+' '.join(stem+'::run();' for stem in stems)+'}\n'
        c.write(folder/'forma/examples'/example/'main.rs',code)
        c.cargo(folder,'build','-p','exact-forma','--example',example,env={'FORMA_ABI':str(c.abi)})
        target=c.target_dir if folder==stock else c.target_dir/'integrated'
        exe=target/'release/examples'/example
        with path.open('wb' if folder==stock else 'rb') as f,subprocess.Popen([exe],stdout=subprocess.PIPE) as child:
            for line in child.stdout:
                if folder==stock:
                    f.write(line);digest.update(line)
                    tag,key,*rest=line.split(b'\t',2)
                    if tag==b'case':
                        case=key.strip().decode()
                        counts[case]=0
                    else:
                        assert tag==b'call' and len(rest)==1
                        counts[case]+=1
                else:
                    original=f.readline()
                    if line!=original:
                        offset=next((i for i,(x,y) in enumerate(zip(original,line)) if x!=y),min(len(original),len(line)))
                        raise AssertionError((case,offset,original[offset:offset+220],line[offset:offset+220]))
                    if line.startswith(b'case\t'):case=line.split(b'\t')[1].strip().decode()
            assert child.wait()==0
            if folder!=stock:assert not f.read(1)
        assert list(counts)==names and all(counts.values())
    path.unlink()
    c.stage[example]={'cases':counts,'calls':sum(counts.values()),'input_and_output_sha256':digest.hexdigest()}
