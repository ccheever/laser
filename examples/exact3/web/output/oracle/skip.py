from pathlib import Path as P
import re,subprocess,os

def bypass(work):
    def stub(m):
        zero='false' if m[2]=='bool' else '0'
        return m[0]+'\n    if std::env::args().nth(1).as_deref()==Some("'+m[1]+'"){return Ok('+zero+');}'
    text=(work/'output.rs').read_text()
    pattern=r'pub fn (web_\w+)\([^\n]+\) -> Result<(\w+), LaserError> \{'
    entries=[name for name,_ in re.findall(pattern,text) if not name.startswith('web_escape_')]
    (work/'skip_bindings.rs').write_text(re.sub(pattern,stub,text))
    smoke=P('oracle/skip.rs').read_text()
    names=re.findall(r'\b(web_\w+)\(',smoke)
    assert sorted(entries)==sorted(names)
    vectors=P('oracle/vectors').read_text().splitlines()
    for key,prefix in dict(ROOT='html 696e6465782e68746d6c 3c2f626f64793e ',CONFIG='config 0 ',
                           CSS='css false ',SCRIPT='script true true ',SCHEME='scheme  ',
                           SHEET='sheet  ',LOCAL='local 73656e64 ').items():
        answer=next(x.split(' ')[-1] for x in vectors if x.startswith(prefix))
        smoke=smoke.replace(key+'_LENGTH',str(len(answer)//2))
    (work/'skip.rs').write_text(smoke)
    subprocess.run(['rustc','--edition=2021','-Awarnings',work/'skip.rs','-L',work,'-lstatic=output','-o',work/'skip'],check=True)
    subprocess.run([work/'skip'],check=True)
    for entry in entries:
        result=subprocess.run([work/'skip',entry],capture_output=True,text=True)
        assert result.returncode!=0 and 'assertion' in result.stderr,(entry,result)
    return entries
if __name__=='__main__':
    import json
    work=P(os.environ['CARGO_TARGET_DIR'])/'web-output'
    entries=bypass(work)
    print(len(entries))
    (work/'refused.json').write_text(json.dumps(entries))
