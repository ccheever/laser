import json, re
from pathlib import Path as P

def style_defs():
    rows = [json.loads(x) for x in P("../styles/oracle/table.jsonl").read_text().splitlines()]
    # The Rust implementation queries only the Print rows and their style bits.
    ids = ",".join(f"{name}={i}" for i,name,*_ in rows)
    table = ",".join(f'(StyleId::{name},"{key}",())' for i,name,_,tag,_,key,_ in rows if tag==0)
    defs = f"""
extern crate self as exact_kernel_style;
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
#[allow(dead_code)]
pub enum StyleId {{{ids}}}
mod styles {{
    use super::StyleId;
    pub const STYLES:&[(StyleId,&str,())]=&[{table}];
    pub const fn css_name(id:StyleId)->&'static str {{
        let mut i=0;
        while i<STYLES.len() {{
            if STYLES[i].0 as u32==id as u32 {{return STYLES[i].1}}
            i+=1;
        }}
        panic!()
    }}
}}
"""
    return defs


def normal(css,work,run,vectors,compare):
    defs = style_defs()
    cases = re.findall(r'let (?:body|corners) = (".*?");',css[css.index("mod tests {"):],re.S)
    assert len(cases)==3
    body = css[css.index("fn split_declarations"):css.index("fn base36_class")]
    path = work/"normalize.rs"
    path.write_text(defs+body+P("oracle/normalize.rs").read_text().replace("/* authored */",",".join(cases)))
    link = ["--cfg","compare","-L",".","-lstatic=webcss"] if compare else []
    run("rustc","-O","--edition=2021","normalize.rs",*link,"-o","normalize",cwd=work)
    output=run(work/"normalize")
    count=None
    if compare:
        output, marker, value=output.rpartition("compared ")
        assert marker
        count,size,rust,k=map(int,value.split())
        assert count==1_000_000
        count=(count,dict(declarations=120000,bytes=size,rust_us=rust,k_us=k))
        print("Reverse order",count[1],flush=True)
    vectors("normalize",output)
    return count

def lit(data):
    return 'b"'+''.join("\\x%02x"%b for b in bytes.fromhex(data))+'"'

def tests(lines):
    for i,row in enumerate(P("oracle/normalize.txt").read_text().splitlines()):
        mask,pref,body,want=row.split(" ")
        lines.append(f'pub fn test_web_css_normal_{i}() -> bool:\n\tfacets fuel\n\treturn web_css_test_normal(prefix: {lit(pref)}, body: {lit(body)}, mask: {mask}, want: {lit(want)})')
