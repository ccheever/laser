"""Install forwarding bodies only in the scratch corpus crate."""
from pathlib import Path
import re

def labels():
    table=Path('computed/names.lsrk').read_text()
    pairs=re.findall(r'if index==(\d+): return lcm_copy\(s: b"([a-z-]+)"',table)
    assert [int(i) for i,_ in pairs]==list(range(76))
    return [label for _,label in pairs]

def replace(s,name,body):
    i=s.index('{',s.index('fn '+name+'('))
    return s[:i+1]+'\n    '+body+s[s.index('\n}',i):]

def adapter():
    root=Path('computed/oracle')
    pack=Path('styles/oracle/pack.rs').read_text().split('#[derive(Default)]')[0].replace('fn pack(', 'pub(super) fn pack(')
    decode=Path('generator/oracle/adapter.rs').read_text().split('pub fn generate(')[0].replace('lc_gen as k,','').replace('fn read(', 'pub(super) fn read(')
    # A declared fixture may lend a static string outside the generator's vocabulary.
    decode=decode.replace('fn unpack(key:',"fn unpack(lent: Option<&'static str>, key:").replace('literal(x)', 'lent.unwrap_or_else(||literal(x))')
    decode=decode.replace('fn read(row:',"fn read(lent: Option<&'static str>, row:").replace('unpack(v[0]', 'unpack(lent,v[0]').replace('read(row, at)', 'read(lent,row, at)')
    body=''.join((root/f).read_text()+'\n' for f in ['fields.rs','adapter.rs','windows.rs','pages.rs','rows.rs'])
    return 'const LABELS:&str="'+''.join(labels())+'";\n'+body+'mod packed { use crate::property; '+pack+'}\nmod decode {'+decode+'}\n'

def install(src,original):
    from transport import transport
    (src/'observed_browser.rs').write_text(transport((original/'browser.rs').read_text()))
    main=src/'main.rs'
    main.write_text(main.read_text().replace('mod browser;', '#[cfg_attr(test, path="observed_browser.rs")] mod browser;')+'\n#[cfg(test)] mod lc_computed;\n')
    (src/'lc_computed.rs').write_text(adapter())
    s=(original/'computed.rs').read_text()
    readers=',\n'.join(f'("{label}", (|b,t| crate::lc_computed::row({i},b,t)) as Read)' for i,label in enumerate(labels()[:72]))
    s=s[:s.index('fn length(')]+'pub const ROWS: &[(&str,Read)] = &['+readers+'];\n'+s[s.index('pub fn names('):]
    for name,call in {
        'names':'names()',
        'engine':'engine(style,text)',
        'browser':'browser(values)',
        'agree':'agree(engine,browser)',
        'expand_repeats':'expand(value)',
        'percentage_failures':'percentage_failures(write,browser)',
        'written_percentage':'percentage(p,false)',
        'binary_fraction_percentage':'percentage(p,true)',
    }.items():
        body='crate::lc_computed::'+call
        s=replace(s,name,body)
    (src/'computed.rs').write_text(s)
    s=(original/'observe.rs').read_text()
    bodies={
        'engine_rows':'crate::lc_computed::engine_rows(document)',
        'declared':'crate::lc_computed::declared(property)',
        'threshold':'crate::lc_computed::control(true,direction as u32,excess,cross)',
        'direction_control':'''let docs=crate::lc_computed::controls();
    let frames=browser.capture(&docs.iter().collect::<Vec<_>>()).unwrap();
    crate::lc_computed::direction(&docs,&frames,rule)''',
        'disagreements':'''let names=computed::names();
    let observed=browser.computed(&[document],&names).unwrap().pop().unwrap();
    let actual=engine_rows(document);
    let values:Vec<_>=observed.iter().take(actual.len()).map(|v|computed::browser(v)).collect();
    crate::lc_computed::compare(label,&actual,&values)''',
    }
    for name,body in bodies.items(): s=replace(s,name,body)
    (src/'observe.rs').write_text(s)
