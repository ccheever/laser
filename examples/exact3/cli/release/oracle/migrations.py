import shutil

def install(oracle,target):
    s=target.read_text()
    a=s.index('pub fn migrate(')
    b=s.index('#[cfg(test)]',a)
    target.write_text(s[:a]+(oracle/'adapter/migrate.rs').read_text()+'\n'+s[b:])

def compare(run,oracle,w,capture=False):
    shutil.copy(oracle/'adapter/migrate.rs',w)
    shutil.copy(oracle/'migration_cases.rs',w)
    run.link(w/'migration_cases.rs','migration_cases','-L','.','-lstatic=manual',crates=('contract',))
    result=run.run(w/'migration_cases')
    if capture:(oracle/'migration.jsonl').write_text(result)
    assert (oracle/'migration.jsonl').read_bytes()==result.encode()
    run.report['migration_cases']=len(result.splitlines())
    print('Migration',run.report['migration_cases'],flush=True)

def controls(run,oracle,w):
    src=(oracle/'migration_cases.rs').read_text()
    first=src.index('        assert_eq!(')
    last=src.index('        let root = r.cwd.join',first)
    src=src[:first]+src[first:last].replace('assert_eq!(', 'let same = (').replace('),\n            (',') == (').replace('),\n            "{i}"\n        );','));')+'''        println!("{}",u32::from(!same));
    }
}
'''
    (w/'file_checks.rs').write_text(src)
    s=(oracle/'adapter/migrate.rs').read_text()
    start=s.index('                let span = k::xcli_files_select')
    end=s.index('                let p = session',start)
    results={}
    for name,pos in [('skip',start),('replace',end)]:
        (w/'migrate.rs').write_text(s[:pos]+'                file = "different.contract";\n'+s[end:])
        run.link(w/'file_checks.rs','file_checks','-L','.','-lstatic=manual')
        answers=run.run(w/'file_checks').splitlines()
        assert len(answers)==48 and answers.count('1')==6
        results[name]=answers.count('1')
    (w/'migrate.rs').write_text(s)
    run.report['migration_controls']=results
    print('File list controls',results,flush=True)
