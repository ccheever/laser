"""Reference runs use the same checkout location as the partial adapter."""
from pathlib import Path
import json, os, re, subprocess
from prepare import prepare, tree, work

def summarize(label,cmd,code):
    log=(work/(label+'.log')).read_text()
    # A failed browser case can print a nested cargo invocation. Only
    # the outer result at the end of each harness counts.
    rx=r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored'
    parts=re.split(r'^\s{3,5}(?:Running |Doc-tests )',log,flags=re.M)
    nums=[]
    for part in parts:
        rows=re.findall(rx,part,re.M)
        if rows: nums.append(rows[-1])
    def scrub(s):
        s=s.replace(str(work),'$TMPDIR').replace(str(work.parent),'$CARGO_TARGET_DIR')
        return re.sub(r'\.tmp[A-Za-z0-9]{6}/','.tmpXXXXXX/',s.replace(str(Path.home()),'$HOME'))
    result=dict(command=' '.join(cmd),code=code,suites=len(nums),
        **{k:sum(int(row[i]) for row in nums) for i,k in enumerate(['passed','failed','ignored'])})
    if code:
        result['targets']=re.findall(r'^    `(-p [^`]+)`$',log,re.M)
        result['errors']=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
        panics=re.findall(r"thread '([^']+)' (?:\(\d+\) )?panicked at ([^\n]+)\n([^\n]*)",log)
        result['messages']={name:scrub(where+' '+line)[:360] for name,where,line in panics}
        result["output"]=scrub(log)[-750:]
    return result

def baseline():
    prepare()
    results={}
    for label,opts in [('routes',['-p','exact-web-routes-check']),('scroll',['-p','exact-static-web','--test','delivery-cold-scroll']),
                       ('lib',['-p','exact-static-web','--lib']),
                       ('fixtures',['-p','exact-static-web','--test','events','--test','authored_data']),
                       ('requests',['-p','exact-static-web','--test','route_requests']),
                       ('web',['-p','exact-static-web'])]:
        key='ref-'+label
        cmd=['cargo','test','--offline','--locked','--no-fail-fast',*opts]
        with (work/(key+'.log')).open('w') as out:
            p=subprocess.run(cmd,cwd=tree,env=dict(os.environ,RUST_TEST_THREADS='2',
                CARGO_NET_OFFLINE='true',TMPDIR=str(work.parent),
                NODE_OPTIONS='--require='+str(Path('oracle/adapter/tmp.cjs').resolve())),stdout=out,stderr=subprocess.STDOUT)
        result=summarize(key,cmd,p.returncode)
        results[label]=result
        print(key,result['passed'],result['failed'],flush=True)
        (work/'baseline-tests.json').write_text(json.dumps(results,indent=2)+'\n')
    return results

def module_cases(run,source):
    region=source/'web/src/regions/data_split.rs'
    s=region.read_text()
    i=s.index('fn route_module(')
    body=s[i:s.index('\n}',i)+2]
    start=next(line for line in (source/'web/src/expr_script.rs').read_text().splitlines() if 'const SCRIPT_START:' in line)
    end=next(line for line in s.splitlines() if line.startswith('const SCRIPT_END:'))
    ref=work/'module.rs'
    ref.write_text('mod expr { '+start+' }\n'+end+'\n'+body+'\n')
    run('rustc','--edition=2021','-O','oracle/generate.rs','-L',work,'-lstatic=websplit','-o',work/'generate',
        env=dict(os.environ,BINDINGS=str(work/'websplit.rs'),REFERENCE=str(ref)))
    counts=json.loads(run(work/'generate'))
    assert sum(counts)==1000000 and all(counts)
    return dict(zip(('success','capacity','utf8','wrapper'),counts))

def text_cases(run,source):
    base=source/'web/src/regions'
    arms=(base/'data_arms.rs').read_text()
    library=(base/'data_library.rs').read_text()
    const=next(x for x in arms.splitlines() if x.startswith('const HEAD:'))
    body=arms[arms.index('    let body = library'):arms.index('    let a = read(')]
    expr=next(x for x in arms.splitlines() if 'let a = read(&format!' in x)
    rust=const+'\nfn arm_source(library:&str)->Result<String,String>{\n'+body
    rust+='Ok('+expr.split('read(&')[1].split(')?;')[0]+')}\n'
    i=library.index('fn word(')
    rust+=library[i:library.index('\n}',i)+2]+'\n'
    i=library.index('!["this"')
    rust+='fn arrow(text:&str)->bool{'+library[i:library.index('\n        }',i)]+'}\n'
    styles=(source/'web/src/sdui/publish.rs').read_text()
    i=styles.index('pub(crate) fn rewrite_dynamic_styles_to_cssom(')
    rust+=styles[i:styles.index('\n}',i)+2]+'\n'
    split=(base/'data_split.rs').read_text()
    i=split.index('    Some(format!(',split.index('fn tab_panel_active_expr('))
    rust+='fn tab_expr(tab:&str)->Option<String>{\n'+split[i:split.index('\n}',i)+2]+'\n'
    parent=Path(os.environ.get('WEB_PARENT','..')).resolve()
    rust+='mod host {\n'+(parent/'shared/adapter/file_map.rs').read_text()+'\n}\n'
    rust+=next(line for line in library.splitlines() if line.startswith("const HEAD:")).replace("const HEAD:", "const MODULE_HEAD:")+'\n'
    ref=work/'text_readers.rs'
    ref.write_text(rust)
    run('rustc','--edition=2021','-O','oracle/reads.rs','-L',work,'-lstatic=websplit','-o',work/'reads',
        env=dict(os.environ,BINDINGS=str(work/'websplit.rs'),REFERENCE=str(ref)))
    wrapped,arrows,modules,scalars,tabs,maps,reads,guard=json.loads(run(work/'reads'))
    assert sum(guard)==1000000 and all(guard)
    assert sum(reads)==1000000 and all(reads)
    assert sum(maps)==1000000 and all(maps)
    assert sum(tabs)==1000000 and all(tabs)
    assert sum(modules)==1000000 and all(modules)
    assert sum(scalars)==0x110000-0x800 and all(scalars)
    assert sum(wrapped)==sum(arrows)==1000000 and all(wrapped) and all(arrows[:3])
    return dict(bindings=compare_rows(run,'bindings',['clear','collision','capacity','span','shape','overlap']),
                share_input=dict(zip(('skipped','utf8','header','valid'),guard)),
                arm_source=dict(zip(('success','capacity','utf8','wrapper'),wrapped)),
                initializer=dict(zip(('inert','captured','utf8'),arrows)),
                style_modules=dict(zip(('unchanged','rewritten','capacity','utf8'),modules)),
                tab=dict(zip(('empty','written','capacity','utf8','no_panel'),tabs)),
                activations=dict(zip(('copied','capacity','utf8','range','missing','truncated'),reads)),
                file_map=dict(zip(('stored','capacity','utf8','truncated','bad_length'),maps)),
                scalar_identifiers=dict(zip(('boundary','identifier'),scalars)))


def compare_rows(run,stem,keys):
    exe=work/(stem+'_cases')
    run('rustc','--edition=2021','-O','oracle/'+stem+'_cases.rs','-L',work,
        '-lstatic=websplit','-o',exe,env=dict(os.environ,BINDINGS=str(work/'websplit.rs')))
    counts=json.loads(run(exe,'1000000'))
    assert len(counts)==len(keys) and sum(counts)==1000000 and all(counts)
    return dict(zip(keys,counts))
