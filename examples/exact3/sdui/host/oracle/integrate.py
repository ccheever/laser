import re
def integrate(run,root,work):
    run(3,'python3','oracle/adapter/install.py',cwd=root)
    for package in ['exact-sdui-host','exact-sdui-server']:
        row,log=run(3,'cargo','test','--offline','--locked','--profile','host-dev','-p',package,cwd=work/'reference')
        row['cases']=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        row['passed']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
        assert row['passed']==len(row['cases'])>0
