"""Assemble the single native page history with the existing K operations."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

here=Path(__file__).resolve().parent.parent


def assemble(folder):
    folder.mkdir(exist_ok=True,parents=True)
    (folder/'fields.lsrk').write_bytes((here.parent/'shared/groups/fields.lsrk').read_bytes())
    text=(here/'history_owner.lsrk').read_text()
    body=(here/'column.lsrk').read_text()
    names=re.findall(r'^from "column.lsrk" import (\w+)',text,re.M)
    assert names and set(names)<=set(re.findall(r'^pub fn (\w+)',body,re.M))
    text=re.sub(r'^from "column.lsrk".*\n','',text,flags=re.M)
    page=(here.parent/'base/page/table.lsrk').read_text().split('@export_abi')[1]
    assert 'pub fn gs_page_publish(' in page
    none=next(line for line in (here.parent/'types.lsrk').read_text().splitlines() if line.startswith('const GS_NONE:'))
    source=none+'\n'+page+(here/'change.lsrk').read_text()+body
    # The owner loader only resolves records. Link executable imports
    # from their actual providers in scratch, with no public C wrappers.
    intro,methods=text.split('fn gs_publish_page(')
    root=folder/'history.lsrk'
    root.write_text(intro+source.replace('@export_abi','').replace('pub fn ','fn ')+'\nfn gs_publish_page('+methods)
    return root


def build(work):
    unit=assemble(work/'history')
    cmd=[os.environ['LASER'],'build',unit,'--owner','GsHistory','--release','--lean','--emit-abi',
         work/'history/abi','--static-lib',work/'libhistory.a','--json']
    out=json.loads(subprocess.check_output(cmd,text=True))
    assert out['verification_mode']=='lean4'
    proof=out['lean_ir']
    summary=dict(source=hashlib.sha256(unit.read_bytes()).hexdigest(),approved=proof['approved'],
                 residual=proof['total']-proof['approved'],command=' '.join(map(str,cmd))
                 .replace(str(work),'$WORK').replace(os.environ['LASER'],'$LASER'))
    (work/'history-proof.json').write_text(json.dumps(summary))
    return work/'history/abi/history.rs'


def probe(work):
    abi=build(work)
    exe=work/'history-session'
    subprocess.run(['rustc','--edition=2021',here/'oracle/history_session.rs','-L',work,
                    '-lstatic=history','-o',exe],check=True,env=dict(os.environ,HISTORY_ABI=str(abi)))
    subprocess.run([exe],check=True)
    return json.loads((work/'history-proof.json').read_text())


def install(src,replace,body):
    work=Path(os.environ['STORE_BUILD'])
    abi=build(work)
    code=abi.read_text()
    for tag in re.findall(r'pub fn r#(gs_history_\w+)\(',code):
        start=code.index('    pub fn r#'+tag+'(')
        i=code.index('\n',start)
        j=code.index('\n',code.index('\n        status(',i)+1)
        wrong={'gs_history_publish':'2','gs_history_mark':'0'}.get(tag,'false')
        code=code[:i]+f'''
        #[cfg(debug_assertions)]
        if crate::store_probe() == "skip:{tag}" && !std::thread::panicking() {{
            eprintln!("SKIPPED {tag}");
            return Err(Error::Refused);
        }}
'''+code[i:j]+f'''
        #[cfg(debug_assertions)]
        if crate::store_probe() == "wrong:{tag}" && !std::thread::panicking() {{
            eprintln!("REPLACED {tag}");
            return Ok({wrong});
        }}
        #[cfg(debug_assertions)]
        if crate::store_probe() == "trace" {{
            static HIT: std::sync::Once = std::sync::Once::new();
            HIT.call_once(|| eprintln!("K_REACHED history.{tag}"));
        }}
'''+code[j:]
    abi.write_text(code)
    path=src.parent/'build.rs'
    path.write_text(path.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-lib=static=history");
    println!("cargo:rerun-if-changed={}/libhistory.a", env!("STORE_BUILD"));'''))
    col=src/'column.rs'
    t=col.read_text()
    t=replace(t,'    /// The revision each row','    meta: Cell<crate::k::GsSide>', '''
    history: Option<RefCell<history::host::Session>>,
''')
    t=replace(t,'    /// The prepared page\'s rows','    pub(crate) holds:', '''    hot: Cell<*mut u8>,
''')
    t=replace(t,'            hot: Cell::new(', '            holds:', '''            hot: Cell::new(std::ptr::null_mut()),
''')
    t=replace(t,'        if self.sides[page].marks.is_empty()', '\n    }','''
        if self.sides[page].history.is_none() {
            let mut session = history::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            assert!(session.gs_history_init(0, self.table.kind.rows as u32).unwrap());
            self.sides[page].history = Some(RefCell::new(session));
        }''')
    t=replace(t,'        // What `mark` relies on:', '        self.prepared.set(page);','''
        assert!(!rows.is_null());
        self.hot.set(rows);
''')
    t=replace(t,'    /// Makes `pages` sides,','    fn grow_sides(', '')
    col.write_text(t+'''
#[allow(dead_code, unused_imports)]
mod history { include!(concat!(env!("STORE_BUILD"), "/history/abi/history.rs")); }

impl Side {
    fn history(&self) -> std::cell::RefMut<'_, history::host::Session> {
        self.history.as_ref().expect("ready page").borrow_mut()
    }
    fn stamp(&self, row: u32, shared: &Shared) {
        let next = self.history().gs_history_mark(0, row, shared.meta.get().revision).unwrap();
        if next == 0 { panic!("attempt to add with overflow"); }
        shared.update(0, next);
    }
}
''')
    marks=src/'column/marks.rs'
    t=marks.read_text()
    t=body(t,'row_marked','''
        self.shared.whole();
        self.close();
        let (page, row) = self.split(index);
        self.sides.get(page).is_some_and(|side| {
            if side.meta.get().floor > since.0 { return true; }
            let Some(history) = &side.history else { return false };
            let mut stamp = [0];
            assert!(history.borrow_mut().gs_history_read(0, row as u32, &mut stamp).unwrap());
            stamp[0] > since.0
        })''')
    t=body(t,'marked_rows','''
        let mut words = [0; 8];
        let Some(history) = &side.history else { return words };
        for (w, word) in words.iter_mut().enumerate().take(self.table.kind.rows/64) {
            let mut fields = [0; 68];
            assert!(history.borrow_mut().gs_history_read(0, w as u32, &mut fields).unwrap());
            let mut probes = [0];
            *word = crate::k::gs_marked_word(&fields[4..], fields[0], fields[1], fields[2],
                fields[3], side.meta.get().floor, since, self.work().fault(Fault::ProbeEveryMark),
                &mut probes).unwrap();
            self.work().add(Count::RowMarksProbed, probes[0]);
        }
        words''')
    marks.write_text(t)
    derive=src/'column/derive.rs'
    t=derive.read_text().replace('self.hot.get().0','self.hot.get()')
    t=replace(t,'                // SAFETY: `prepare` named this page:', '                let insert =','''
                let at = to.hot.get();
                // SAFETY: prepare selected this page and the initialized mask word.
                let mask = unsafe { &Kind::mask(to.page(page))[i] };
''')
    t=replace(t,'                // SAFETY: `recent` is', '                while rows != 0 {','''
                assert!(to.sides[page].history().gs_history_announce(0, i as u32, rows).unwrap());
''')
    t=t.replace('unsafe { (*marks.add(row)).set(to.shared.advance()) };',
                'to.sides[page].stamp(row as u32, &to.shared);')
    derive.write_text(t)


if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        if sys.argv[1:]==['fast']:
            import owner_fast
            unit=assemble(Path(tmp))
            # Inject a refusal after several successful appends and also
            # at the later publication of the cutoff record. Retry both.
            code=unit.read_text().replace('fn gs_history_init(', 'fn gs_history_init(fail_at: u32, ')
            code=code.replace('if not data.push(', 'if i==fail_at or not data.push(')
            code=code.replace('if window.push(', 'if fail_at!=600 and window.push(')
            unit.write_text(code)
            owner_fast.replay(unit,here/'oracle/history_fast.lsrk')
        else:
            print(probe(Path(tmp)))
