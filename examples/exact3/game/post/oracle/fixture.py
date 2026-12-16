"""Run the example on a wide host and observe its bytes before pointer export."""
import os
from pathlib import Path
root=Path(os.environ['RUST_TREE'])/'game/post'
work=Path(os.environ['W'])
source=(root/'examples/lit_wasm.rs').read_text()
source=source.replace('../tests/',str(root/'tests')+'/')
source=source.replace('pub extern "C" fn lit_frames() -> u32','pub fn lit_frames() -> Vec<u8>')
source=source.replace('Box::leak(out.into_boxed_slice()).as_ptr() as usize as u32', 'out')
source+='\nfn main(){use std::io::Write;std::io::stdout().write_all(&lit_frames()).unwrap();}\n'
(work/'fixture.rs').write_text(source)
source=source.replace('let mut bytes = Vec::new();','let mut lengths=Vec::new();let mut bytes=Vec::new();')
source=source.replace('bytes.extend((frame.len() as u32).to_le_bytes());','lengths.push(u32::try_from(frame.len()).expect("frame length"));')
i=source.index('    let mut out =')
j=source.index('\n}',i)
source=source[:i]+'''    let mut out=vec![0;lengths.len().checked_add(1).and_then(|n|n.checked_mul(4)).and_then(|n|n.checked_add(bytes.len())).expect("frame storage")];
    assert_eq!(bindings::gp_frames(&lengths,&bytes,&mut out).unwrap() as usize,out.len());
    out'''+source[j:]+'\n#[allow(dead_code)] #[path="abi/post.rs"] mod bindings;\n'
(work/'adapter.fixture.rs').write_text(source)
