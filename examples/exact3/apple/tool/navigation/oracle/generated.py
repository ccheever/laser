"""Compile private, original test expressions with generated K bindings."""
import json
import shutil
import subprocess
from pathlib import Path
import workspace as ws


def compare(run, work):
    tests = ws.rust/'apple/tool/tests'
    phase = (tests/'navigation_phase.rs').read_text()
    paint = (tests/'navigation/paint_capture.rs').read_text()
    lib = (tests.parent/'src/lib.rs').read_text()

    def body(text, start):
        i = text.index(start)
        return text[i:text.index('\n}',i)+2]

    # The PNG decoder and JSON projection remain Rust. Supply clipped
    # rectangles in the same representation used by read_presented_pixels.
    image = paint[paint.index('pub(super) struct Screenshot'):paint.index('    pub(super) fn open')]
    image += paint[paint.index('    fn label_background'):]
    ink = paint[paint.index('        let background = image.label_background'):paint.index('        label["ink"]')]
    ink = ink.replace('label["shown"] == true','shown')
    args = ws.launch_helpers().split('const MODAL_ARGS')[0].replace('use exact_apple_tool::strings;', 'use std::path::Path;')
    margins = body((tests/'navigation/painted_margins.rs').read_text(),'fn margin_points')
    formula = 'fn points(width:f64,height:f64,bar_y:f64,bar_height:f64)->[[f64;2];7]{'+margins[margins.index('    [\n'):]
    reference = '\n'.join([formula,body(phase,'fn fixture_attributes('), body(lib,'pub fn strings('),
                            args, image.replace("pub(super) ", ""), 'fn ink(image:&Screenshot,[x0,y0,x1,y1]:[usize;4],shown:bool)->([u8;3],u32){',
                            ink, '(background,ink)}'])
    (work/'reference.inc').write_text(reference)
    for name in ['generated.rs','adapter/swift.rs']:
        shutil.copyfile(Path('oracle')/name,work/Path(name).name)
    # Instrument the generated ABI after status validation. An early return
    # in either shim cannot earn credit for reaching the native routine.
    abi = work/'abi/navigation.rs'
    code = abi.read_text()
    helpers = ['animation','departing','scene']
    for index,name in enumerate(helpers):
        start = code.index('pub fn at_navigation_'+name+'(')
        pos = code.index('    Ok(out_ret)',start)
        code = code[:pos]+f'    crate::CALLS[{index}].fetch_add(1, crate::Ordering::Relaxed);\n'+code[pos:]
    abi.write_text(code)
    run('rustc','--edition=2021','-O','generated.rs','-L','.','-l','static=navigation','-o','generated')
    result = json.loads(run('./generated'))
    result['bypass_refused']=[]
    for i, name in enumerate(helpers):
        proc = subprocess.run(['./generated',str(i)], cwd=work, text=True, capture_output=True)
        assert proc.returncode==42 and proc.stderr.strip()==f'skipped K helper {i}', proc
        result['bypass_refused'].append(name)
    print('Generated comparison',result,flush=True)
    assert set(result['cases'])=={'animation','departing','scene','attributes','launch','pixel','label'}
    assert all(n>=1000000 for n in result['cases'].values())
    assert all(result['refusals'].values())
    return result
