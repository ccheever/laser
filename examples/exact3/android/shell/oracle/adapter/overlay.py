"""Assemble an isolated Cargo workspace. No writes through symlinks to the pin."""
from pathlib import Path
import os, shutil, re

def replace(text, start, end, body):
    lo = text.index(start)
    return text[:lo] + body + text[text.index(end,lo):]

def prepare(work,run):
    root = Path(os.environ['RUST_TREE']).resolve()
    dest = Path(os.environ['TMPDIR'])/'integration-tree'
    if dest.exists():
        if not (dest/'.ash-overlay').exists(): raise RuntimeError(dest)
        shutil.rmtree(dest)
    # Preserve workspace paths used by include_str!, JNI fixtures and Cargo.
    shutil.copytree(root,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (dest/'.ash-overlay').touch()
    shell = dest/'android/shell'
    src = shell/'src'
    abi = shell/'ash'
    abi.mkdir()
    (abi/'Cargo.toml').write_text('[package]\nname="ash-shell-abi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (abi/'lib.rs').write_text((work/'abi/shell.rs').read_text())
    shutil.copy(work/'libash.a',abi)
    (abi/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=ash");
    println!("cargo:rerun-if-changed=libash.a");
}''')
    manifest = shell/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nash = { package = "ash-shell-abi", path = "ash" }'))
    lock = dest/'game/Cargo.lock'
    old = lock.read_text()
    i = old.index('dependencies = [',old.index('name = "exact-android-shell"'))+len('dependencies = [')
    lock.write_text(old[:i]+'\n "ash-shell-abi",'+old[i:]+'\n[[package]]\nname = "ash-shell-abi"\nversion = "0.1.0"\n')
    adapter = Path('oracle/adapter')
    shutil.copy(adapter/'clock.rs',src)
    view = src/'view.rs'
    data = replace(view.read_text(),'impl Insets {','#[derive(Clone, Copy, Debug, PartialEq)]','')
    view.write_text(data[:data.index('pub(crate) fn valid_extent')]+(adapter/'view.rs').read_text())
    post = src/'post.rs'
    data = post.read_text()
    before = data[:data.index('#[derive(Default)]')].replace('use std::collections::VecDeque;', '')
    statuses = data[data.index('/// Typed enqueue'):data.index('#[derive(Default)]\nstruct State')]
    post.write_text(before + statuses + (adapter/'post.rs').read_text() + data[data.index('#[cfg(test)]\nmod tests'):])
    patch_input(src,adapter)
    patch_lifecycle(src,adapter)
    patch_boundary(src,adapter,work,run)
    for path in (root/'android/shell').rglob('*.rs'):
        rel = path.relative_to(root/'android/shell')
        if 'tests' in rel.parts or path.name=='tests.rs':
            assert (shell/rel).read_bytes()==path.read_bytes()
    return dest/'game'

def integrate(work, run):
    game = prepare(work,run)
    counts = {}
    for name in ['exact-android-shell','exact-game-android']:
        data = run('cargo','test','--offline','--locked','--no-fail-fast','-p',name,
                   '--','--test-threads=2',cwd=game)
        (work/(name+'.log')).write_text(data)
        counts[name] = sum(map(int,re.findall(r'test result: ok\. (\d+) passed',data)))
        assert counts[name]>0
    return counts

def patch_input(src,adapter):
    path=src/'input.rs'
    s=path.read_text().replace('BTreeMap, ','')
    s=s.replace('[self.x_px / self.density, self.y_px / self.density]',
                '[self.x_px,self.y_px].map(|p|f32::from_bits(ash::ash_points(p.to_bits(),self.density.to_bits()).unwrap()))')
    s=replace(s,'/// A world coordinate','/// Whether `a`','')
    s=replace(s,'    let quantized =','#[derive(Clone, Copy, Debug, PartialEq, Eq)]',
              '    ash::ash_farther(anchor[0],anchor[1],a[0],a[1],b[0],b[1]).unwrap()\n}\n\n')
    s=replace(s,'#[derive(Clone, Debug, Default)]\npub struct PadReservations','#[derive(Clone, Default)]\npub(crate) struct Inputs',(adapter/'input.rs').read_text())
    s=replace(s,'        INPUT_CAPACITY\n            .saturating_sub','    /// Fits a move',
              '        ash::ash_spare(self.len() as u32,self.held_pointers as u32,self.keys.len() as u32,self.pads.count() as u32).unwrap() as usize\n    }\n')
    s=replace(s,'        match sample.phase {\n            Phase::Down if held ==','        self.push(Input::Key(sample));','''        match ash::ash_key(sample.phase as u32,held.is_some(),held==Some(sample.code),sample.repeat_count,self.spare() as u32).unwrap() {
            1=>{ Arc::make_mut(&mut self.keys).insert(contact,sample.code); }
            2=>{ Arc::make_mut(&mut self.keys).remove(&contact); }
            3=>return Repeat,
            _=>return Refused,
        }
''')
    s=replace(s,'        sample.density.is_finite()', '    // What the move does',
              '        ash::ash_projectable(sample.x_px.to_bits(),sample.y_px.to_bits(),sample.density.to_bits()).unwrap()\n    }\n')
    path.write_text(s)

def patch_lifecycle(src,adapter):
    path=src/'crossing/lifecycle.rs'
    data=replace(path.read_text(),'struct Post {','// A new applied edge',(adapter/'lifecycle.rs').read_text())
    path.write_text(data.replace('StampedLifecycle, LIFECYCLE_CAPACITY};','StampedLifecycle};'))
    path=src/'crossing.rs'
    data=replace(path.read_text(),'        let was_focused =','            let deferred =','''        let tag=lifecycle::pack(stamp.edge).0;
        let flags=ash::ash_apply(tag,accepted,self.resumed,self.window_focused).unwrap();
        self.resumed=flags&1!=0;
        self.window_focused=flags&2!=0;
        let focused=flags&3==3;
        if flags&4!=0 {
''')
    data=replace(data,'            if self.loss_waits\n                && matches!', '                self.save_suffix.get_or_insert','            if ash::ash_save(tag,self.loss_waits).unwrap() {\n')
    path.write_text(data.replace('StampedLifecycle, LIFECYCLE_CAPACITY};','StampedLifecycle};'))
    path=src/'input.rs'
    data=replace(path.read_text(),'        if focused != self.focused {','            self.focused = focused;', '''        let effect=ash::ash_focus(self.focused,focused,self.len() as u32).unwrap();
        if effect==0 {return false}
        if effect!=1 {
''')
    path.write_text(data.replace('if self.len() == INPUT_CAPACITY {','if effect==3 {'))

def patch_boundary(src,adapter,work,run):
    os.environ['ASH_ABI']=str(work/'abi')
    run('rustc','--edition=2021',adapter/'constants.rs','-L',work,'-lstatic=ash','-o',work/'constants')
    table=run(work/'constants')
    path=src/'boundary.rs'
    data=replace(path.read_text(),'macro_rules! table {','// The Android library',table)
    data=replace(data,'const fn hash_field','pub(crate) mod handlers;', '')
    path.write_text('#[cfg(target_os = "android")]\nuse crate::android as _;\n'+data)
    path=src/'android/events.rs'
    data=replace(path.read_text(),'macro_rules! decode_key {','#[cfg(test)]\npub(crate) use',(adapter/'events.rs').read_text())
    path.write_text(data)
    path=src/'boundary/handlers.rs'
    data=path.read_text().replace('super::BOUNDARY_FINGERPRINT','ash::ash_fingerprint().unwrap()')
    data=data.replace('open || !self.holders.is_empty()', 'ash::ash_retain(open,self.holders.len() as u64).unwrap()')
    data=replace(data,'        let refusal = match (u32::try_from(width)','        if let Some(refusal)', '''        let refusal=match ash::ash_change(width,height).unwrap() {
            0=>{holder.extent=[width as u32,height as u32];None}
            1=>Some(ExtentRefusal::Negative),
            2=>Some(ExtentRefusal::UnsupportedExtent),
            _=>unreachable!()
        };
''')
    data=replace(data,'        fn read_insets(', '        let [width_px, height_px]', '''        if !ash::ash_insets([status,navigation,caption,cutout].as_flattened()).unwrap() {
            return Err(InsetRefusal::Negative);
        }
        let read_insets=|s:[i32;4]|Ok::<_,InsetRefusal>(Insets(s.map(|x|x as u32)));
''')
    data=replace(data,'                if facts.derive().is_none() {','                completed_holder = true;', '''                let valid=facts.derive().is_some();
                let published=valid && self.publish_facts(token,facts,at_ns);
                match ash::ash_publication(valid,published,!published && self.holders[&token].id.completed()).unwrap() {
                    0=>return Ok(()),
                    1=>{self.insets_observed=true;return Ok(())}
                    2=>{},
                    3=>return Err(InsetRefusal::Projection),
                    4=>{refused_projection=true;continue}
                    _=>unreachable!()
                }
''')
    data=replace(data,'    let phase = match action.kind {','            return input(MotionInput::Moves(','''    let request=ash::ash_motion(action.kind,action.flags).unwrap();
    let phase=match request {
        1|2=>Phase::Down,3=>Phase::Up,4=>Phase::Cancel,
        5=>{
''')
    data=data.replace('        3 => {\n            return input(MotionInput::Cancel', '        6 => {\n            return input(MotionInput::Cancel')
    data=replace(data,'    let fresh = action.kind == 0;', '    match pointers.nth(index)', '''    let fresh=request==1;
    let index=ash::ash_motion_index(action.kind,action.index as u64).unwrap() as usize;
''')
    path.write_text(data)
