from source import *

def compare_rules():
    eq='controls/equivalent.rs'
    code=forward((SRC/eq).read_text())
    for f in ['structure','swap_box_sizing','wrap_text','first_difference']:
        code=code.replace('fn '+f+'(', 'pub(super) fn '+f+'(')
    code=code.replace('let size=crate::lc::lc_eq_structure','if crate::skip("structure"){return out;}\nlet size=crate::lc::lc_eq_structure')
    code=code.replace('let n=crate::lc::lc_eq_box','if crate::skip("box"){return 0;}\nlet n=crate::lc::lc_eq_box')
    code=code.replace('let status=crate::lc::lc_eq_first','if crate::skip("first"){return Ok(());}\nlet status=crate::lc::lc_eq_first')
    code=code.replace('crate::lc::lc_eq_flip(axis,r[0],r[2]).unwrap()', 'if crate::skip("flip"){r[0]}else{crate::lc::lc_eq_flip(axis,r[0],r[2]).unwrap()}')
    mods={eq:'\nmod forwarded{use super::*;\n'+code+'\n}\n'+read('reference')+read('compare'),
          'controls/equivalent_tests.rs':lambda s:s.replace('fn control_documents()', 'pub(super) fn control_documents()'),
          'controls/mod.rs':'pub fn rules(){equivalent::compare_rules();}'}
    pack=Path('styles/oracle/pack.rs').read_text().replace('fn pack(p:', 'pub(crate) fn pack(p:')
    bridge=Path('generator/oracle/adapter.rs').read_text().split('pub fn generate(')[0].replace(
        'lc_gen as k,','').replace('fn unpack(key:', 'pub(crate) fn unpack(key:')
    body='mod lc_styles {use crate::{property,document};\n'+pack+'\n}\nmod lc_generator{'+bridge+'''}
mod lc {include!(concat!(env!("LC_LIB"),"/equivalence.rs"));}
fn skip(key:&str)->bool{
    static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    SKIP.get_or_init(||std::env::args().nth(1).unwrap_or_default())==key
}
fn main(){controls::rules();}
'''
    exe=compile_oracle('equivalence_rules',body,mods,['equivalence'])
    log=run(exe)
    result=json.loads(log.split(b'COMPARED ')[-1])
    assert result['documents']>10000 and min(result['applied'])>0 and min(result['declined'])>0
    result['bypass_refused']=[]
    for key in ('structure','box','first','flip'):
        assert b'rewrite mismatch' in run(exe,key,failure=True),key
        result['bypass_refused'].append(key)
    return result
