"""Expose private sinks only inside disposable comparison builds."""
from pathlib import Path
def install(root,integrated):
    home=root/'src/style/calc'
    def item(file,name):
        s=(home/file).read_text()
        i=s.index('fn '+name+'(')
        return s[i:s.index('\n}',i)+2]+'\n'
    source=(Path(__file__).parent/'probe.inc').read_text()
    source+=item('text.rs','value').replace('number(v)','decimal(v)')
    source+='pub '+item('k_parse.rs' if integrated else 'parse.rs','number')
    if integrated:
        source=source.replace('Entry::Tree(n.clone())', 'Entry::Tree(super::bridge::Held::new(n.clone()))')
        source=source.replace('use super::text::number as decimal;', '')
        source+='fn sample_cell(n:&Node,e:&Env)->Option<u64>{let words=super::bridge::cell_tree(n,e); (words[0]>>32==0).then_some(words[1])}\n'
        source+='pub fn input_len(n:usize)->Option<u32>{super::bridge::input_len(n)}\n'
        source+='fn raw(r:&mut Reader)->Option<Node>{super::bridge::scan(r)}\n'
    else:
        source+='fn sample_cell(n:&Node,e:&Env)->Option<u64>{n.value(e,None).map(f64::to_bits)}\n'
        source+='pub fn input_len(n:usize)->Option<u32>{u32::try_from(n).ok()}\n'
        source+='const REM:u8=128;\n'+item('wire.rs','node')
        source+='fn raw(r:&mut Reader)->Option<Node>{node(r,0,&mut 0)}\n'
    (home/'ks_observe.rs').write_text(source)
    p=home/'mod.rs'
    s=p.read_text()
    if 'pub mod ks_observe;' not in s:
        with p.open('a') as f:f.write('\n#[doc(hidden)] pub mod ks_observe;\n')
