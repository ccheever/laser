"""Call the two private fixture writers with the original asset inputs."""
import json,re,tempfile
from pathlib import Path

def collect(rust,work,run):
    fixtures=rust/'apple/tool/tests/list'
    def function(filename,needle):
        text=(fixtures/filename).read_text()
        pos=text.index('fn '+needle+'(')
        body=text[pos:text.index('\n}',pos)+2]
        return re.sub(r'include_(str|bytes)!\("([^"]+)"\)',lambda m:
            'include_'+m[1]+'!('+json.dumps(str(fixtures/m[2]))+')',body)
    code='''use std::{fs,os::unix::fs::symlink,path::{Path,PathBuf}};
type Result<T>=std::result::Result<T,String>;
fn root()->PathBuf{std::env::current_dir().unwrap()}
'''+function('measurement.rs','cards')+'\n'+function('window_work.rs','source')
    code+='''
fn main(){
    let tmp=PathBuf::from(std::env::args_os().nth(1).unwrap());
    for rows in [100,800] {cards(&tmp,rows).unwrap();}
    for rows in [100,10_000] {source(&tmp,rows).unwrap();}
    let origin="http://127.0.0.1:4321";
    let authored=fs::read_to_string("apps/apple-list/app.contract").unwrap();
    let page="https://list.example/rows/{n}";
    assert_eq!(authored.matches(page).count(),1);
    fs::write(tmp.join("live"),authored.replace(page,&format!("{origin}/rows/{{n}}"))).unwrap();
    let authored=fs::read_to_string("session/ios/tests/nested_paging/placements.contract").unwrap();
    let anchor="http://127.0.0.1:1";
    assert_eq!(authored.matches(anchor).count(),1);
    fs::write(tmp.join("placements"),authored.replace(anchor,origin)).unwrap();
}
'''
    assert 'authored.replace(page, &format!("{}/rows/{{n}}", http.origin))' in fixtures.with_suffix('.rs').read_text()
    assert 'authored.replace(anchor, &origin)' in (fixtures.parent/'nested_paging/placements.rs').read_text()
    (work/'templates.rs').write_text(code)
    run(['rustc','--edition=2021','templates.rs'])
    data=[]
    with tempfile.TemporaryDirectory(dir=work) as d:
        tmp=Path(d)
        run([str(work/'templates'),str(tmp)],cwd=rust)
        def item(path,old,new,out):
            data.append([path.name,path.read_text(),old,new,True,(tmp/out).read_text()])
        for rows in [100,800]:
            item(fixtures/'measurement/cards.contract','ROW_COUNT',str(rows),f'cards-{rows}/app.contract')
        for rows in [100,10000]:
            item(fixtures/'window.contract','ROW_COUNT',str(rows),f'{rows}/app.contract')
        item(rust/'apps/apple-list/app.contract','https://list.example/rows/{n}','http://127.0.0.1:4321/rows/{n}','live')
        item(rust/'session/ios/tests/nested_paging/placements.contract','http://127.0.0.1:1','http://127.0.0.1:4321','placements')
    return data
