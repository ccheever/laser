"""Extract Rust leaves without importing the web crate or copying its compiler output."""
from pathlib import Path
import os


def leaves(work):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    head=(src/'head.rs').read_text()
    native=(src/'native_route.rs').read_text()
    static=(src/'static_pages.rs').read_text()
    def body(s,fn):
        start=s.index('fn '+fn+'(')
        return s[start:s.index('\n}',start)+2]
    def between(s,a,b):
        start=s.index(a)
        return s[start:s.index(b,start)]
    methods=between(native,'impl Proof {','#[derive(Clone, Debug, PartialEq, Eq, Serialize)]')
    expr=between(native,'let file_scripted =','let mut targets')
    expr=expr.replace('tab_scripted.contains(&record.file)','tab').replace('record.','')
    msg=between(static,'    let list = if dropped.len()', '    let fallback_target').replace('dropped.len()','count')
    formats=between(static,'        format!(\n            "Previously published static URL','    )\n    .into())')
    name=between(head,'format!("head/{}.html"', ';').replace('documents.len()','i')
    path=work/'decisions_reference.rs'
    path.write_text('\n'.join([
        body(head,'field'),body(head,'patch_end').replace('crate::census::','census::'),methods,
        'fn filename(i:u64)->String {'+name+'}',
        'fn scripted(fixed_script:bool,tab:bool,activation_script:bool,shape_script:bool,stripped:bool,literal_regions:bool)->bool {'+expr+'file_scripted}',
        'fn remedy(first:&str,fallback_target:&str,count:usize,fix:bool)->String {'+msg+'let (msg,hint)=('+formats+'); if fix {hint} else {msg}}']))
    os.environ['DECISIONS']=str(path)
