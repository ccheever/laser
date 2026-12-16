"""Compare actual Line payloads before and after a stock substitution."""
from pathlib import Path
import os
import re
import shutil
import sys
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent / 'oracle'))
from run import run, commands, scratch
from integrate import flags_for

driver = """
#[cfg(test)]
pub(in crate::lines) fn answer(p: PreparedRef<'_>, b: BreakPoint, available:f64, sync:bool)
    -> (Line, f64, usize) {
    let mut job=PaintJob::new(p,0,b,LayoutUnit::ZERO,0.,available);
    job.synchronous=sync;
    let mut shaper=DeterministicShaper{em:1.};
    for polls in 1..=10000 {
        if let Poll::Ready((line,used))=job.poll(p,&mut shaper,&mut Budget::new(1)){
            return (line,used,polls);
        }
    }
    panic!("paint stalled")
}
"""


def check():
    begin = len(commands)
    target = scratch / 'answers'
    target.mkdir(exist_ok=True)
    expected = set((root/'oracle/native.txt').read_text().split())
    for owner, crate, name in [(False,'engine_k','engine'),(True,'te_ink','te_ink')]:
        code = (scratch / ('te_ink' if owner else 'native') / (name+'.rs')).read_text()
        for entry in sorted(expected):
            if owner != entry.startswith('te_ink_'): continue
            header = 'pub fn r#'+entry[7:]+'(' if owner else 'pub fn '+entry+'('
            start = code.index(header)
            status = '        status(' if owner else '    LaserError::from_status(st)?;'
            end = code.index('\n',code.index(status,start))
            code = code[:end]+f'\n    crate::PAINT_TRACE.lock().unwrap().insert("{entry}");'+code[end:]
        code += """
pub static PAINT_TRACE: std::sync::Mutex<std::collections::BTreeSet<&'static str>>
    = std::sync::Mutex::new(std::collections::BTreeSet::new());
"""
        (target/(crate+'.rs')).write_text(code)
        run('rustc','--crate-type=rlib','--crate-name',crate,'--edition=2021','-O',
            '-L','native=.','-l','static='+name,'answers/'+crate+'.rs','-o','answers/lib'+crate+'.rlib')
    stage = target/'pair'
    shutil.copytree(scratch/'integrated',stage,dirs_exist_ok=True)
    lines = stage/'text/engine/src/lines'
    stock = lines/'stock'
    original = scratch/'stock/text/engine/src/lines'
    stock.mkdir(exist_ok=True)
    for part in ['paint.rs','pieces.rs']:
        shutil.copyfile(original/part,stock/part)
    shutil.copytree(original/'paint',stock/'paint',dirs_exist_ok=True)
    # Only rename the inherent method to avoid defining Prepared::paint twice.
    source = stock/'paint.rs'
    raw = source.read_text()
    assert raw.count('pub(crate) fn paint(')==1
    source.write_text(raw.replace('pub(crate) fn paint(', 'pub(crate) fn stock_paint(')+driver)
    (stock/'mod.rs').write_text('use super::*; pub(super) mod paint; mod pieces;\n')
    # Witness the actual allocation at seal, before returning through poll.
    proxy = driver.replace('sync:bool)', 'sync:bool, fault:Option<(&str,&mut Line)>)')
    proxy = proxy.replace('Ready((line,used))', 'Ready((mut line,used))')
    proxy = proxy.replace('return (line,used,polls);', """
            drop(job);
            if let Some((name, stock))=fault {
                if engine_k::PAINT_TRACE.lock().unwrap().contains(name) ||
                   te_ink::PAINT_TRACE.lock().unwrap().contains(name) {
                    core::mem::swap(&mut line,stock);
                }
            }
            return (line,used,polls);""")
    proxy += """
pub(super) static SEALED: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
"""
    for file,point,rows in [('paint.rs','let count=self.ink.0.seal(0).unwrap();','self.glyphs'),
                            ('paint/fast.rs','let line = Line {','glyphs')]:
        path = lines/file
        data = path.read_text()
        assert data.count(point)==1
        witness = 'SEALED.store('+rows+'.as_ptr() as usize,std::sync::atomic::Ordering::SeqCst);'
        path.write_text(data.replace(point,witness+'\n        '+point))
    with (lines/'paint.rs').open('a') as f: f.write(proxy)
    with lines.with_suffix('.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod stock;\n#[cfg(test)] mod answer;\n')
    shutil.copyfile(root/'oracle/answer.rs',lines/'answer.rs')
    flags={k:v.replace(str(scratch/'libengine_k.rlib'),str(target/'libengine_k.rlib'))+
           f' --extern te_ink={target}/libte_ink.rlib -L dependency={target}' for k,v in flags_for(True).items()}
    out = run('cargo','test','--offline','--locked','--lib','-p','exact-text',
              '--target-dir',target/'build','lines::answer::te_paint_answer','--','--exact','--nocapture',
              cwd=stage,env=dict(os.environ,**flags))
    assert 'test result: ok. 1 passed' in out
    names = set(re.findall(r'stock line refused (te_\w+)',out))
    assert len(re.findall(r'stock line refused (te_\w+)',out)) == len(names)
    lines_checked = len(re.findall(r'paired line \d+ (?:true|false)',out))
    print('typed lines',lines_checked,'refused',len(names),'unseen',sorted(expected-names),flush=True)
    assert names == expected and lines_checked
    return dict(commands=commands[begin:],lines=lines_checked,stock_line_refused=sorted(names))

if __name__=='__main__':
    check()
