import json
from pathlib import Path
def select(path):
    unique={}
    for line in Path(path).open():
        op,f,id,s,x,m,result=json.loads(line)
        key=(op,f,id,x,str(m),str(result) if 'Err' in result else '')
        if op not in (5,17) or len(s)<1024: key+=(s,)
        if key not in unique or (len(line),line)<(len(unique[key]),unique[key]): unique[key]=line
    return ''.join(sorted(set(unique.values())))

def extra(root,work,run):
    import os,re,shutil
    src=root/'web/src'
    topo=(src/'viewport_topology.rs').read_text()
    topo=topo[topo.index('#[derive'):topo.index('fn pointer_difference')]
    topo=topo[:topo.index('    pub(super) fn new')]+topo[topo.index('    pub(super) fn is_empty'):]
    for path in src.glob('viewport-*.js'):shutil.copy(path,work)
    code='mod topology {\n'+topo+'''
    pub fn vectors(){
        for field in Field::ALL {
            super::record(8,0,field as u32,"","",Ok(field.read()));
            for input in ["n","v[2]"]{
                super::record(9,0,field as u32,input,"",Ok(field.valid(input)));
            }
        }
        for mask in [0,1,2,4,8,16,32,48,63]{
            let watches=Watches(Field::ALL.into_iter().filter(|f|mask&(1<<(*f as u32))!=0).collect());
            let mut s=String::new();
            watches.install(&mut s,"check");
            super::record(10,mask,0,"check","",Ok(s));
            let mut s=String::new();
            watches.close(&mut s,"check");
            super::record(11,mask,0,"check","",Ok(s));
            let mut s=String::new();
            watches.refresh(&mut s);
            super::record(12,mask,0,"","",Ok(s));
        }
    }
}
'''
    listing=(src/'viewport_list.rs').read_text()
    code+='\n'.join(line for line in listing.splitlines() if line.startswith('pub(crate) const'))+'\n'
    code+='fn compute(value:&str,development:bool,split:bool,id:u32)->Result<String,String>{\n'
    code+=listing[listing.index('    let rows = value'):listing.index('    if scope.flat')].replace('plan.facts.development','development').replace('crate::routes::split::active(plan, census)','split')
    code+='Ok(compute)}\n'
    forms=re.findall(r'Ok\((format!\("viewportList.*?\))\)',listing)
    for name,form in zip(['flat','inline'],forms):
        code+='fn '+name+'(id:u32,inputs:&str,compute:&str)->String{'+form.replace('{name}','{compute}')+'}\n'
    events=(src/'events.rs').read_text()
    code+=events[events.index("pub(crate) fn replace_once("):events.index("/// The runner appends")]
    code+=listing[listing.index('const RUNTIME:'):listing.index('#[cfg(test)]')]
    code+='fn dom(mut source:String, retire:&str)->Result<String,String>{\n'
    dom=listing[listing.index('    let hook = crate::active'):listing.index('    Ok(source)')+len('    Ok(source)')]
    code+=dom.replace('crate::active::events::replace_once','replace_once').replace('plan.facts.flat_view.get()', 'true').replace('plan.facts.development','true').replace('crate::list_window::containment(plan)','true')+'\n}\n'
    code+=listing[listing.index('const DOM_HOOKS:'):listing.index('pub(crate) fn dom(')]
    pointer=(src/'viewport_pointer.rs').read_text()
    analysis=(root/'plan/analysis/src/viewport.rs').read_text()
    code+='# [derive(Clone,Copy,Default)]\n'+analysis[analysis.index('pub enum Pointer {'):analysis.index('    }\n',analysis.index('        match self {',analysis.index('impl Pointer {')))+5]+'\n}}\n'
    code+=next(l for l in pointer.splitlines() if l.startswith('const POINTERS'))
    code+='\n#[derive(Default)] struct Sheet{nodes:std::collections::BTreeSet<u32>,css:String}\nimpl Sheet {\n'
    code+=pointer[pointer.index('    fn style_rules'):pointer.index("struct Inputs<")]
    rs=work/'extra.rs'
    rs.write_text(code+Path('oracle/extra.rs').read_text())
    run('rustc','--edition=2021',rs,'-o',work/'extra')
    result=[]
    for line in run(work/'extra').splitlines():
        op,f,id,s,x,err,value=line.split('\t')
        result.append([int(op),int(f),int(id),bytes.fromhex(s).decode(),bytes.fromhex(x).decode(),[],
            {'Err' if int(err) else 'Ok':bytes.fromhex(value).decode()}])
    return ''.join(json.dumps(row,ensure_ascii=False,separators=(',',':'))+'\n' for row in result)

def generated(work,run):
    import os
    src=(work/'extra.rs').read_text().split('fn main(){')[0]
    path=work/'generated.rs'
    path.write_text(src+Path('oracle/generated.rs').read_text())
    run('rustc','--edition=2021','-O',path,'-L',work,'-lstatic=viewport','-o',work/'generated',
        env=dict(os.environ,ABI=str(work/'viewport.rs')))
    cases,refused=map(int,run(work/'generated').split())
    assert cases>=1_000_000
    return dict(seed=1879,cases_each=cases,operations=['field','compute','region call','pointer style','valid','dom'],refused=refused)
