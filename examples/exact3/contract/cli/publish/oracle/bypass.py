import os,re,shutil,subprocess

def bypass(root,work,run,results):
    code=(work/'abi/publisher.rs').read_text()
    pattern=r'(?m)^pub fn (cli_\w+)\(.*?\) -> Result<.*?> \{$'
    names=re.findall(pattern,code)
    assert names and set(names)==set(re.findall(r'k::(cli_\w+)\(', (root/'oracle/bypass.rs').read_text()))
    def early(m):
        return m[0]+'\n    if std::env::var("SKIP_PUBLISH").as_deref()==Ok("'+m[1]+'") {return Ok(Default::default())}'
    (work/'guarded.rs').write_text(re.sub(pattern,early,code))
    shutil.copyfile(root/'oracle/bypass.rs',work/'bypass.rs')
    run(2,'bypass_build',['rustc','--edition=2024','-O','bypass.rs','-L','native=.','-l','static=publisher','-o','bypass'])
    run(2,'entries_live',['./bypass'])
    entry=dict(name='skip_each_binding',command='SKIP_PUBLISH=$entry ./bypass',cwd='$WORK',refused=[])
    results['rungs']['2'].append(entry)
    for name in names:
        p=subprocess.run(['./bypass'],cwd=work,env=dict(os.environ,SKIP_PUBLISH=name),capture_output=True,text=True)
        if p.returncode!=101 or 'assertion' not in p.stderr:
            raise RuntimeError('early return failed to produce an assertion: '+name+' '+p.stderr[-250:])
        entry['refused'].append(name)
    entry['tested']=len(names)
    print('binding bypasses refused',len(names))
