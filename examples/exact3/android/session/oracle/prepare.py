import shutil
from pathlib import Path
def prepare(crate,rust):
    if (crate/'build.rs').is_file(): (crate/'build.rs').unlink()
    shutil.copytree(rust/'android/session',crate,dirs_exist_ok=True)
    examples=crate/'examples'
    examples.mkdir(exist_ok=True)
    text=(crate/'tests/runtime_vector.rs').read_text()
    chart=text[text.index('    let valid'):text.index('    assert_eq!(scene.ops')]
    chart+='    targets(targets);\n'.replace('targets(targets)','crate::targets(targets)')
    chart+='    println!("wire\\t{}\\t0",hex(&wire));\n'
    (examples/'chart.inc').write_text('{\n'+chart+'    scene\n}\n')
    bomb=text[text.index('    let dash_bomb'):text.index('    assert!(Hwui')]
    bomb+='''    for w in [&wire, &vec![0; 70_000]] {
        let error=HwuiVectorScene::decode(w,0,0,"",false).unwrap_err();
        println!("wire\\t{}\\t{}",if w.len()>65536 {"huge".to_string()} else {hex(w)},ERRORS.iter().position(|s| *s==error).unwrap());
    }
'''
    (examples/'bomb.inc').write_text('{\n'+bomb+'}\n')
    errors=Path('oracle/adapter/tape.rs').read_text().split('const ERRORS:')[1]
    (examples/'harvest.rs').write_text(Path('oracle/harvest.rs').read_text()+'\nconst ERRORS:'+errors)
