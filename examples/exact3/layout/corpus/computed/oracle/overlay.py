"""Wire the computed-value operations into the disposable test crate."""
from pathlib import Path

def install(src,original):
    main=src/'main.rs'
    main.write_text(main.read_text()+'\n#[cfg(test)] mod lc_computed;\n')
    (src/'lc_computed.rs').write_bytes(Path('computed/oracle/adapter.rs').read_bytes())
    s=(original/'computed.rs').read_text()
    for name,call in {
        'names':'names()',
        'browser':'browser_value(values,i)',
        'border':'measurement(width.raw() as u32,false)',
        'agree':'agree(engine,browser)',
        'expand_repeats':'expand(value)',
    }.items():
        i=s.index('{',s.index('fn '+name+'('))
        body='crate::lc_computed::'+call
        if name=='browser': body='(0..ROWS.len()).map(|i|'+body+').collect()'
        s=s[:i+1]+'\n    '+body+s[s.index('\n}',i):]
    old='format!("{}%", f64::from(p) * 100.)'
    assert old in s
    (src/'computed.rs').write_text(s.replace(old,'crate::lc_computed::measurement(p.to_bits(),true)'))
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
