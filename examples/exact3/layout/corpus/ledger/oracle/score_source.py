from pathlib import Path

def bridge():
    geo=Path('oracle/adapter/geometry.rs').read_text()
    unpack=Path('generator/oracle/adapter.rs').read_text().split('fn read(')[0]
    unpack=unpack.replace('lc_gen as k,','').replace('fn unpack(', 'pub(super) fn unpack(')
    return (geo[geo.index('fn flags('):geo.index('pub type Frames')]+
        geo[geo.index('const EDGES'):geo.index('impl fmt::Display')]+
        geo[geo.index('fn tape('):geo.index('pub fn compare(')].replace('fn difference(', 'fn difference_from_words(')+
        Path('ledger/oracle/score.rs').read_text()+
        '\nmod convert {'+unpack+'}\n'+Path('ledger/oracle/html.rs').read_text()+Path('ledger/oracle/candidates.rs').read_text())

def replace_methods(s):
    for name,body in [('row','crate::lc_ledger::row(self)'),('index','crate::lc_ledger::index(self)'),
                      ('from_reading','crate::lc_ledger::score(corpus,document,expected,reading,false,None).unwrap()')]:
        i=s.index('{',s.index('fn '+name+'('))
        s=s[:i+1]+'\n        '+body+s[s.index('\n    }',i):]
    return s
