"""Harvest the original expressions in tests that call render-core directly."""
from pathlib import Path
import os
root=Path(os.environ['RUST_TREE'])/'game/post/tests'
work=Path(os.environ['W'])
def between(file,start,end):
    s=(root/(file+'.rs')).read_text()
    i=s.index(start)
    return s[i:s.index(end,i)]
prefix=between('linear','const SIGNATURE:','impl Effect for Gain')
lexer=between('linear','    let source = format!(\n        "fn position()', '    assert!(assembled.contains("@builtin(position)')
shader=between('cinematic_post','    let body = r#"\n@vertex fn v(', '    validate_wgsl("time_test"')
wrong=between('lit','    struct Wrong(bool);','\n}\n#[test]')
wrong=wrong.replace('assert!(message.contains("wrong-target") && message.contains("wrong target"));',
    'assert!(message.contains("wrong-target") && message.contains("wrong target")); answers.push(u8::from(linear));')
assert 'answers.push' in wrong
(work/'renderer.rs').write_text('''
use exact_game_core::*;
use exact_game_render_core::*;
use exact_gpu_device::Capabilities;
#[derive(Clone,Copy,Debug,PartialEq,Data)]
struct Fielded;
'''+prefix+'''
fn main(){
    let mut answers=Vec::new();
    std::panic::set_hook(Box::new(|_|{}));
'''+lexer+shader+wrong+'''
    for data in [source.as_bytes(),assembled.as_bytes(),body.as_bytes(),shader.text.as_bytes(),&answers] {
        println!("{}",data.iter().map(|v|format!("{v:02x}")).collect::<String>());
    }
}
''')
