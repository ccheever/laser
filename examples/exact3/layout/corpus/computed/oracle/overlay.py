"""Install forwarding bodies only in the scratch corpus crate."""
from pathlib import Path

def replace(s,name,body):
    i=s.index('{',s.index('fn '+name+'('))
    return s[:i+1]+'\n    '+body+s[s.index('\n}',i):]

def install(src,original):
    main=src/'main.rs'
    main.write_text(main.read_text()+'\n#[cfg(test)] mod lc_computed;\n')
    root=Path('computed/oracle')
    (src/'lc_computed.rs').write_text(''.join((root/f).read_text()+'\n' for f in ['fields.rs','adapter.rs']))
    s=(original/'computed.rs').read_text()
    readers=',\n'.join(f'(|b,t| crate::lc_computed::engine(b,t).swap_remove({i})) as Read' for i in range(72))
    s=s[:s.index('fn length(')]+'''
pub static ROWS: std::sync::LazyLock<Vec<(&'static str,Read)>> = std::sync::LazyLock::new(|| {
    names().into_iter().zip(['''+readers+''']).collect()
});
''' +s[s.index('pub fn names('):]
    for name,call in {
        'names':'names()',
        'engine':'engine(style,text)',
        'browser':'browser_value(values,i)',
        'agree':'agree(engine,browser)',
        'expand_repeats':'expand(value)',
        'percentage_failures':'percentage_failures(write,browser)',
        'written_percentage':'percentage(p,false)',
        'binary_fraction_percentage':'percentage(p,true)',
    }.items():
        body='crate::lc_computed::'+call
        if name=='browser': body='(0..ROWS.len()).map(|i|'+body+').collect()'
        s=replace(s,name,body)
    (src/'computed.rs').write_text(s)
    s=(original/'observe.rs').read_text()
    i=s.index('        for ((name, _)')
    s=s[:i]+'''        for (row,(engine,browser)) in engine.iter().zip(&browser).enumerate() {
            let d=crate::lc_computed::difference(label,index,row,engine,browser);
            if !d.is_empty(){failures.push(d);}
        }'''+s[s.index('\n    }',i):]
    i=s.index('    let [width, height] = if cross')
    (src/'observe.rs').write_text(s[:i]+'''    let pair=crate::lc::lc_observe_threshold(excess,cross).unwrap();
    let (width,height)=(pair as u16,(pair>>16) as u16);
'''+s[s.index('    document.children.push(',i):])
