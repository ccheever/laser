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
