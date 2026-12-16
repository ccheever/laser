"""Forward implemented decisions in a scratch copy. Never edit the test modules."""
import os
from pathlib import Path
import shutil

tree = Path(os.environ["RUST_TREE"])
root = Path("integrated")
shutil.copytree(tree, root, symlinks=True)
src = root / "game/core/src"


def change(file, before, after):
    path = src / (file + ".rs")
    code = path.read_text()
    assert code.count(before) == 1, (file,before)
    path.write_text(code.replace(before,after))


def section(file, first, last, replacement):
    text = (src / (file + ".rs")).read_text()
    start = text.index(first)
    change(file, text[start:text.index(last,start)], replacement)


change("present", "mod driver;", """
#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    #[link(name="frames",kind="static")]
    extern "C" {}
    include!(env!("FRAME_ABI"));
}
mod driver;""")
change("present","self.same && self.used == self.declared",
       "k::gc_frames_retains(self.same,self.used as u64,self.declared as u64).unwrap()")
change("present","always || self.all || !self.scopes.groups[group].initialized",
       "k::gc_frames_full(always,self.all,self.scopes.groups[group].initialized).unwrap()")
section("present","#[derive(Default)]\npub(crate) struct PendingBreaks","/// The person's settings",
        (Path(__file__).parent/'notices.rs').read_text()+'\n')
for name,expr in [('seed','>> _seed as u32 & 1'),('fault','& (1 << _fault as u32)')]:
    change('present',f'self.faults.get() {expr} != 0',
           f'k::gc_frames_fault(self.faults.get(),_{name} as u32).unwrap()')
    change('present',f'self.faults.get() | (1 << {name} as u32)',
           f'k::gc_sim_seed_present(self.faults.get(),{name} as u32).unwrap()')

# Keep the caller's Cell as the wire image. The K meter owns the
# counted/disabled view, field order and presentation-only reset.
columns = "gathered comparisons visited copied allocated membership scope_slots user_steps page_probes row_probes full_slots watermarks lookups judgments replayed".split()
fields = ', '.join(columns)
section('present', '    pub fn work(&self) -> PresentWork {', '    #[cfg(debug_assertions)]\n    pub fn inject', f"""
    fn report(&self, reset: bool) -> PresentWork {{
        #[cfg(debug_assertions)]
        let PresentWork {{ {fields} }} = self.work.get();
        #[cfg(debug_assertions)]
        let mut words = [{fields}];
        #[cfg(not(debug_assertions))]
        let mut words = [0; 15];
        assert!(k::gc_frames_report(&mut words, cfg!(debug_assertions), reset).unwrap());
        let [{fields}] = words;
        PresentWork {{ {fields} }}
    }}

    pub fn work(&self) -> PresentWork {{
        self.report(false)
    }}

    pub fn reset(&self) {{
        #[cfg(debug_assertions)]
        self.work.set(self.report(true));
    }}

""")

d = 'present/driver'
change(d,'scopes.stale || !scopes.sequence_published',
       'k::gc_frames_reset_sequence(scopes.stale,scopes.sequence_published).unwrap()')
section(d,'let all =','scopes.unfinished = true;',"""let all = k::gc_frames_all(
        scopes.unfinished, work.fault(Fault::PresentKeepsLooks), outside.is_some(),
        scopes.stale, w.tick().0, scopes.tick.0, scopes.settings != Some(*settings),
        scopes.fault(PresentFault::MissSettings), work.fault(Fault::RerunEveryScope)).unwrap();
    """)
change(d,'value.saturating_add(delta)','k::gc_frames_charge(value,delta).unwrap()')

s = 'present/scopes'
section(s,'if let Some(g) = self.scopes.group_at(turn)', 'self.scopes.groups.push(Group {',"""let existing = self.scopes.group_at(turn);
        let turn_action = k::gc_frames_turn(existing.is_some(), self.fixed,
            existing.map_or(0, |g| g.component), component,
            cfg!(debug_assertions) && existing.is_some_and(|g| g.at != at)).unwrap();
        if turn_action==750 { self.sequence_mismatch(at); }
        if existing.is_none() {
            """)
change(s,"match self.stale {\n            true => Revision(0),\n            false => self.since,\n        }",
       "Revision(k::gc_frames_since(self.stale,self.since.0).unwrap())")
change(s,'let now = crate::read::tick_key',"""let due = |t: (u32,u32)| k::gc_frames_due(scopes.tick.0,read.world.tick().0,
        (u64::from(t.0)<<32)|u64::from(t.1)).unwrap();
    let now = crate::read::tick_key""")
change(s,'let prior = crate::read::tick_key(scopes.tick);','')
path=src/'present/scopes.rs'
assert path.read_text().count('prior < *tick && *tick <= now')==2
path.write_text(path.read_text().replace('prior < *tick && *tick <= now',
    'k::gc_frames_outside_due(scopes.tick.0,read.world.tick().0,(u64::from(tick.0)<<32)|u64::from(tick.1)).unwrap()',1)
    .replace('prior < *tick && *tick <= now','due(*tick)'))
for file in [s,'present/publish']:
    change(file,'run.key_peak > 4 * run.key_used.max(1)',
           'k::gc_frames_release_writer(run.key_peak as u64,run.key_used as u64).unwrap()')
change('present/publish','''prior.scope != run.scope
                        && (equal(previous_key == key)
                            || (instance && equal(previous_key.0 == key.0)))''',
       '''prior.scope != run.scope && {
                        let matches = match (&previous_key.0, &key.0) {
                            (Owner::Instance { scope: a, key: x }, Owner::Instance { scope: b, key: y }) => {
                                let cmp = if x.len() <= 4 && y.len() <= 4 {
                                    k::gc_frames_pair(u32::MAX, a.0, a.1, x, b.0, b.1, y).unwrap()
                                } else {
                                    let packed = |s: &(u32,u32)| (u64::from(s.0)<<32)|u64::from(s.1);
                                    let mut next = [0];
                                    loop {
                                        let i = next[0] as usize;
                                        let code = k::gc_frames_piece(packed(a),packed(b),x.len() as u64,
                                            y.len() as u64,next[0],&x[i..x.len().min(i+4096)],
                                            &y[i..y.len().min(i+4096)],&mut next).unwrap();
                                        if code != 4 { break code; }
                                        assert!(next[0] > i as u64);
                                    }
                                };
                                match cmp {
                                    1 | 3 => false,
                                    2 => true,
                                    _ => panic!("invalid instance owner comparison"),
                                }
                            }
                            _ => previous_key.0 == key.0,
                        };
                        let same = equal(matches && previous_key.1 == key.1);
                        let owner = same || (instance && equal(matches));
                        k::gc_frames_conflict(true, owner, instance, same).unwrap()
                    }''')

change('present/publish', 'c.scope_slots.saturating_add(1)',
       'k::gc_frames_charge(c.scope_slots, 1).unwrap()')

# Both publication paths ask K for every equality and edit request.
delta_loop=Path(__file__).with_name('delta.rs').read_text().rstrip()
section('present/publish', '                if delta {', '\n            }\n            self.report.removed',
        delta_loop)
section(s, '                let mut before = old.reads.other.as_slice();',
        '\n            }\n            if k::gc_frames_release_writer', """
                let before = old.reads.other.as_slice();
                let after = run.reads.other.as_slice();
                let delta = true;
""" + delta_loop + """
                if let Some(path) = std::env::var_os("FRAME_RETAINED") {
                    std::fs::write(path, [u8::try_from(d.action).unwrap()]).unwrap();
                }""")
change('present/publish','let mut before = old.reads.other.as_slice();','let before = old.reads.other.as_slice();')
change('present/publish','let mut after = if run.live','let after = if run.live')

t='present/targets'
section(t,'if cross + whole == 0','&& w.world',"""if k::gc_frames_sparse(cross!=0,whole!=0,member==Some(slot),
                old_rule || unrelated || self.scopes.seeded(PresentSeed::WalkEveryMark),
                pages as u64,w.world.len() as u64).unwrap()
                """)
section(t,'if force || !targets.windows', 'targets.dedup();',"""let result = k::gc_frames_order(targets,force).unwrap();
        self.scopes.count(|c| {
            c.comparisons += result.comparisons;
            c.visited += 2 * targets.len() as u64;
        });
        targets.truncate(result.count as usize);
        """)
change(t,'targets.dedup();','')
section('present/shared', '        let summary =', '\n    }\n}\n',
        Path(__file__).with_name('shared.rs').read_text().rstrip())
original=(tree/'game/core/src/present/shared.rs').read_text()
assert (src/'present/shared.rs').read_text().split('mod tests {',1)[1]==original.split('mod tests {',1)[1]
for p in (root/'game/core').rglob("*.rs"):
    if p.parent == src/'present' or p == src/'present.rs':
        continue
    assert p.read_bytes()==(tree/p.relative_to(root)).read_bytes()

# K orders the buffer, spare, contraction and release calls. The game
# owns each erased value and may unwind after clear() takes it.
section('present','let drops = self.drops && !self.seeded(PresentSeed::KeepStaged);',
    'self.staging.retire();',"""let keep = self.seeded(PresentSeed::KeepStaged);
        let spares = !self.seeded(PresentSeed::KeepSpares);
        let retain = self.fault(PresentFault::RetainDeclarations);
        while let Some(&i) = self.active.last() {
            let run = &self.staging[i];
            let (local, live, count) = (run.drops, run.live, run.rows.len() as u64);
            let (mut action, mut index) = (0, 0);
            loop {
                let r = k::gc_frames_cleanup(action, index, count, self.drops, local,
                    keep, spares, retain, live).unwrap();
                (action, index) = (r.action, r.index);
                match action {
                    1 => self.staging[i].rows[index as usize].1.clear(),
                    2 => drop(self.staging[i].rows[index as usize].2.spare.take()),
                    3 => self.staging[i].drops = false,
                    4 => {
                        let run = &mut self.staging[i];
                        contract(&mut run.rows, run.used);
                    }
                    5 => self.staging.release(i),
                    6 => break,
                    _ => panic!("invalid cleanup request {action}"),
                }
            }
            self.active.pop();
        }
        """)

# Lend the live count slices without allocation. Explicit dependencies
# need only their tag and optional schema slot at this boundary.
path=src/'present/scopes.rs'
body=path.read_text()
start=body.index('    let change = |count: &mut u32|',body.index('pub(super) fn change_reads'))
assert body[start:].count('\n}')==1
change('present/scopes',body[start:],'''    let columns = columns.as_flattened_mut();
    assert!(k::gc_frames_change_own(reads.first, &reads.own, columns, add).unwrap());
    for dep in &reads.other {
        let (tag, slot) = match *dep {
            Dep::Row(slot, _) => (0,slot),
            Dep::Column(slot) => (1,slot),
            Dep::Resource(slot) => (2,slot),
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            Dep::Look(..) => (3,0),
            Dep::Life(_) => (4,0),
            Dep::Lives => (5,0),
            Dep::Epoch(_) => (6,0),
            Dep::Tick => (7,0),
            Dep::Revision => (8,0),
            Dep::Reset => (9,0),
            Dep::Before(_) => (10,0),
        };
        assert!(k::gc_frames_change_other(tag,slot as u64,columns,kinds,add).unwrap());
    }
}
''')

change('present/driver','''if recorder.aborted.get() && !p.scopes.fault(PresentFault::CatchClearsAbort) {
        return p.report;
    }
    if p.turn < p.scopes.groups.len() {''','''let decision = k::gc_frames_decide(recorder.aborted.get(),
        p.scopes.fault(PresentFault::CatchClearsAbort), p.turn as u64,
        p.scopes.groups.len() as u64).unwrap();
    if decision == 0 { return p.report; }
    if decision == 2 {''')
change('present/driver','''map(|dep| match dep {
            Dep::Epoch(i) => read.epochs.at.get(*i as usize).copied().unwrap_or(0),
            _ => 0,
        })''','''map(|dep| {
            let epoch = if let Dep::Epoch(i) = dep { Some(*i) } else { None };
            k::gc_frames_epoch(epoch.is_some(), epoch.unwrap_or_default(), &read.epochs.at).unwrap()
        })''')

section('present/scopes','#[derive(Default)]\npub(super) struct Declarations',
        '#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]\nmacro_rules! refusals',
        Path(__file__).with_name('run_owner.rs').read_text())
section('present','        (run.same, run.declared, run.published) =',
        '        // A run that aborted', '        run.prepare_directory();\n')

change(s,'pub(super) type ScopeTable = exact_game_store::Sparse<Scope>;',
       Path(__file__).with_name('pages.rs').read_text()+'\n'+Path(__file__).with_name('users.rs').read_text())
change(s,'pub(super) users: PreparedMap', 'pub(super) readers: Readers,\n    pub(super) users: PreparedMap')
change(s,'users: PreparedMap::default(),', 'readers: Readers::default(),\n                users: PreparedMap::default(),')
change(s,'std::mem::swap(&mut old.reads, &mut run.reads);',
       'std::mem::swap(&mut old.reads, &mut run.reads);\n                if run.scope.1!=u32::MAX { g.scopes.sync(run.scope.1); }')
change('present/publish','g.scopes.resize(key, false, true);',
       'g.scopes.resize(key, false, true);\n            } else {\n                g.scopes.sync(key);')
change('present/publish','g.users.commit(self.scopes.epoch);','''g.users.commit(self.scopes.epoch);
            g.publish_users(self.read.recorder.unwrap().wake.get().is_some());''')
section(s,'    let now = crate::read::tick_key', '    let Some(group) = group else', '')
section(s,'    let users = &scopes.groups[group].users;', '\n    None\n}', '''    if scopes.fault(PresentFault::ScanResourceUsers) {
        for (dep, key) in scopes.groups[group].users.keys() {
            scopes.count(|c| c.user_steps += 1);
            if matches!(dep, Dep::Before(tick) if due(*tick)) { targets.push(*key); }
        }
    } else {
        scopes.groups[group].select(Dep::Before(crate::read::tick_key(scopes.tick)),read.world.tick().0,scopes,targets);
    }''')
section(t,'        #[cfg(debug_assertions)]\n        let before = g.users.comparisons();',
        '\n    }\n\n    pub(super) fn order','        g.select(dep,0,self.scopes,targets);')

# Compare retained output against the previous publication, which can
# differ from the attempted Run prefix after cancellation.
change('present/publish','run.same && run.used == run.declared || assume_same',
       'run.retains_keys() || assume_same')
section('present/publish','                && !old\n                    .rows',
        '\n            {\n                run.keys', '''                && !(old.rows.len() == run.used && old.rows.iter().zip(&run.rows[..run.used])
                    .all(|(prior,(key,_,_))| prior.1 == key.1 && match (&prior.0,&key.0) {
                        (Owner::Instance {scope: a,key: x},Owner::Instance {scope: b,key: y}) =>
                            match k::gc_frames_pair(u32::MAX,a.0,a.1,x,b.0,b.1,y).unwrap() {
                                1 | 3 => false,
                                2 => true,
                                _ => panic!("unavailable publication key"),
                            },
                        _ => prior.0 == key.0,
                    }))''')
change('present/driver','read.epochs.at.get(i as usize).copied().unwrap_or(0)',
       'k::gc_frames_epoch(true,i,&read.epochs.at).unwrap()')

# Use the same mask layout when walking sparse member pages and when
# a marked row is encountered in the ordinary column iterator.
path=src/'present/targets.rs'
body=path.read_text()
assert body.count('s.reads.has(slot)')==2
path.write_text(body.replace('s.reads.has(slot)',
    'k::gc_read_contains(s.reads.first,&s.reads.own,slot as u64).unwrap()'))
