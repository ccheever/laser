"""Return the control answer without entering K. The trace must refuse it."""
import os,re
from check import tree,work

# The first two fixtures admit the product and have empty refusal lists.
# The three accepted user-select cases read text, text, none in that order.
entries={
    'appearance':('appearance','paint::painted_box_fixture_is_admitted_with_appearance','true'),
    'appearance_effects':('appearance','appearance_fixture_retires_the_four_style_refusals','true'),
    'style_rows':('appearance','appearance_fixture_retires_the_four_style_refusals','0'),
    'native_hints':('text_styles','selectable_prose_requires_passive_uikit_text_or_a_box','true,true,false'),
    'uses_box_transforms':('box_shadow','ios_box_shadow_only_compiles','0'),
}

def observed(row,name):
    return row['calls'].get('at_selection_'+name,0)>0

def controls(suite):
    bridge=tree/'apple/tool/src/at_bridge.rs'
    original=bridge.read_text()
    source=original
    for name in entries:
        pattern=r'(pub fn at_selection_'+name+r'\(.*?\) -> Result<\w+, LaserError> \{)'
        code='''
    if std::env::var("APPEARANCE_BYPASS").as_deref()==Ok("ENTRY") {
        let path=std::env::var("APPEARANCE_REPLIES").unwrap();
        let values=std::fs::read_to_string(&path).unwrap();
        let (first,rest)=values.split_once(',').unwrap_or((&values,""));
        std::fs::write(&path,rest).unwrap();
        return Ok(first.parse().unwrap());
    }
'''.replace('ENTRY',name)
        source,n=re.subn(pattern,lambda m:m[1]+code,source)
        assert n==1
    bridge.write_text(source)
    replies=work/'replies'
    results={}
    try:
        for name,(target,test,answers) in entries.items():
            if target=='box_shadow' and os.uname().sysname!='Darwin': continue
            replies.write_text(answers)
            env=dict(APPEARANCE_BYPASS=name,APPEARANCE_REPLIES=str(replies))
            row=suite('bypass-'+name,'exact-apple-tool',['--test',target],['--exact',test],env)
            assert row['exit']==0 and row['passed']==1 and not replies.read_text(),(name,row)
            assert not observed(row,name)
            results[name]=dict(command=row['command'],passed=row['passed'],refused_by_trace=True)
    finally: bridge.write_text(original)
    return results
