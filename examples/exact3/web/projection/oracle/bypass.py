"""Exercise real adapter entries against marked ABI replies and seed two ways to skip each."""
from pathlib import Path
import os

def detect(work, run):
    adapter=Path("oracle/adapter/mod.rs").read_text()
    source=Path(os.environ["BINDINGS"]).read_text()
    names=["escape","record_region_link","painted"]
    for name in names:
        pos=source.index("    Ok(out_ret)",source.index("pub fn web_projection_"+name+"("))
        # Perturb only the probe's returned data, after successful status.
        source=source[:pos]+"    dst[0] ^= 1;\n"+source[pos:]
    marked=work/"marked.rs"
    marked.write_text(source)
    driver=['#![allow(unused,unreachable_code)]','include!(env!("REFERENCE"));']
    expected=[]
    for mode in ("actual","skip","replace"):
        body=adapter
        if mode!="actual":
            for name,expr in zip(names,('crate::escape(text)','crate::record_region_link(links,href)','Ok(vec![0,0])')):
                prefix='pub fn '+name+'('
                begin=body.index('{',body.index(prefix))+1
                end=body.index('\n}',begin)
                body=body[:begin]+'\n    '+expr+body[end:]
                if mode=="skip":
                    dummy={'escape':'String::new()', 'record_region_link':'()', 'painted':'Ok(Vec::new())'}[name]
                    body=body[:begin]+'\n    return '+dummy+';'+body[begin:]
                expected.append(mode+'_'+name)
        driver.append('mod '+mode+' {\n'+body+'\n}')
        driver.append('fn '+mode+'_escape() -> bool { '+mode+'::escape("<")=="\\x27lt;" }')
        driver.append('fn '+mode+'_record_region_link() -> bool { let mut links=vec![]; '+mode+'::record_region_link(&mut links,"/x"); links==[".x"] }')
        driver.append('fn '+mode+'_painted() -> bool { '+mode+'::painted(&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&[]).unwrap()==[1,0] }')
    driver.append('fn main(){')
    for name in names:
        driver.append('assert!(actual_'+name+'());')
    for name in expected:
        driver.append('assert!(!'+name+'()); println!("'+name+'");')
    driver.append('}')
    path=work/"detect.rs"
    path.write_text('\n'.join(driver))
    saved=os.environ["BINDINGS"]
    try:
        os.environ["BINDINGS"]=str(marked)
        run("rustc","--edition=2021",path,"-L",work,"-lstatic=projection","-o",work/"detect")
    finally:
        os.environ["BINDINGS"]=saved
    hits=run(work/"detect").splitlines()
    assert hits==expected
    return hits
