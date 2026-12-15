"""Install the K owners in the disposable Rust workspace only."""
from pathlib import Path


def splice(source, start, end, replacement):
    a = source.index(start)
    b = source.index(end, a)
    return source[:a] + replacement + source[b:]


def replace(source, old, new, count=1):
    assert source.count(old) == count, old
    return source.replace(old, new)


def lifecycle(path):
    src = replace(path.read_text(), 'use alloc::collections::{BTreeSet, VecDeque};',
                  'use ce_bindings as k;')
    src = splice(src, '    activity: SessionActivity,', 'impl<E> Lifecycle<E>', '''
    queue: [u64; 68],
    log: Vec<u64>,
    cursor: u32,
    records: Vec<SessionRecord>,
    spent_wakes: Vec<u64>,
}

''')
    src = splice(src, '            activity: SessionActivity::Running,', '    /// Activity records', '''
            queue: {
                let mut q = [0; 68];
                assert!(k::ce_lifecycle_select(&mut q).unwrap());
                q
            },
            log: Vec::new(),
            cursor: 0,
            records: Vec::new(),
            spent_wakes: Vec::new(),
        }
    }

''')
    src = splice(src, '    fn record(&mut self, input: SessionInput', '    #[allow(dead_code)]',
                 Path('oracle/adapter/session.rs').read_text() + '\n')
    src = replace(src, 'self.activity == SessionActivity::Suspended',
                  'k::ce_lifecycle_suspended(&self.queue).unwrap()')
    src = replace(src, 'detail: "Suspended".into(),', 'detail: ce_engine_detail(7, ""),')
    src = replace(src, 'self.presented = true;',
                  'assert!(k::ce_lifecycle_presented(&mut self.queue, true).unwrap());', 2)
    src = replace(src, 'self.presented |= verdict == Verdict::Accepted;',
                  'assert!(k::ce_lifecycle_presented(&mut self.queue, verdict == Verdict::Accepted).unwrap());')
    src = splice(src, '        if self.engine.lifecycle_session() != session', '    fn reply(', '''
        match k::ce_lifecycle_refuse(self.engine.lifecycle_session(), session).unwrap() {
            8 => Verdict::WrongSession,
            258 => self.record(input),
            other => panic!("bad refusal {other}"),
        }
    }

''')
    src = splice(src, '    fn drive<T>(&mut self,', '    fn wake_verdict(',
                 Path('oracle/adapter/clock.rs').read_text() + '\n')
    src = splice(src, '        if verdict == Verdict::OwnerGone', '            Verdict::Consumed', '''
        if k::ce_lifecycle_consumed(&self.spent_wakes, owner.unwrap_or_default(),
            owner.is_some(), verdict == Verdict::OwnerGone).unwrap() {
''')
    src = splice(src, '    fn reconcile_posted_events(', 'impl<E: CoreLifecycle, P: LifecyclePublisher<E>> Engine for',
                 Path('oracle/adapter/lifecycle.rs').read_text() + '\n')
    from . import requests
    path.write_text(requests.install(src, replace))


def install(package):
    from . import canonical
    canonical.install(package / 'src')
    lifecycle(package / 'src/lifecycle.rs')
    path = package / 'src/lib.rs'
    src = replace(path.read_text(), 'use alloc::collections::VecDeque;',
                  Path('oracle/adapter/typed_queue.rs').read_text())
    src = splice(src, '    let Some(rows) = held_rows else {', '\n}\n',
                 Path('oracle/adapter/pairs.rs').read_text().rstrip())
    src = replace(src, 'mod journal;', 'mod journal;\nmod ce_route;\nmod ce_image;')
    (path.parent / 'ce_image_transport.rs').write_bytes(
        Path('vendor/plan/values/oracle/adapter/transport.rs').read_bytes())
    (path.parent / 'ce_image.rs').write_text(
        '#[cfg(exact_core_no_std)]\nuse crate::no_std_prelude::*;\n' +
        Path('oracle/adapter/image.rs').read_text() + '\n' +
        Path('vendor/engine/core-data/oracle/adapter/tables.rs').read_text())
    src = replace(src, 'queue: VecDeque<QueuedInput>', 'queue: InputQueue')
    src = replace(src, 'queue: VecDeque::new()', 'queue: InputQueue::new()')
    src = replace(src, '(links.property_mask & allow_mask) & !TABS | tabs(&plan)',
                  'ce_bindings::ce_link_mask(links.property_mask, allow_mask, TABS, tabs(&plan)).unwrap()')
    src = splice(src, '        #[cfg(exact_core_no_std)]\n        {\n            if self.queue.len() == QUEUE_BOUND',
                 '    /// A widget can publish', Path('oracle/adapter/enqueue.rs').read_text())
    src = splice(src, '        if self.view.status.in_flight()\n            || self',
                 '    /// Set the display grid', Path('oracle/adapter/measure.rs').read_text())
    src = splice(src, '    /// Opt-in native button', '    /// Open a session scoped',
                 Path('oracle/adapter/configure.rs').read_text())
    from . import product
    src = product.install(src, replace, splice)
    src = splice(src, '    fn record_with_arrival(', '\n}\n',
                 Path('oracle/adapter/turn.rs').read_text())
    src = splice(src, '    fn forget_turns(', '    fn retire_step(',
                 Path('oracle/adapter/forget.rs').read_text() + '\n')
    src = splice(src, '    fn live_clock(', '    fn deadline(',
                 Path('oracle/adapter/live.rs').read_text() + '\n')
    src = splice(src, '    pub fn take_layout_retirement(', '    /// A product built with its generated links',
                 Path('oracle/adapter/layout_take.rs').read_text() + '\n')
    src = splice(src, '    fn retire_step(&mut self) -> bool {', '\n}\n\nimpl<const EDITS:',
                 Path('oracle/adapter/retire.rs').read_text().rstrip())
    src = splice(src, '    fn post(&mut self, event: Event)', '    #[cfg(not(exact_core_no_std))]\n    fn post_worker(',
                 Path('oracle/adapter/post.rs').read_text())
    src = splice(src, '    fn run(&mut self) -> Verdict {', '    fn deliver(&mut self,',
                 Path('oracle/adapter/run.rs').read_text() + '\n' +
                 Path('oracle/adapter/sync.rs').read_text() + '\n')
    src = splice(src, '    fn deliver(&mut self,', '    fn take_work(',
                 Path('oracle/adapter/deliver.rs').read_text() + '\n')
    src = splice(src, '    fn resize(&mut self,', '    fn acknowledge(',
                 Path('oracle/adapter/resize.rs').read_text() + '\n')
    src = splice(src, '    fn armed_deadline(', '\n}\n',
                 Path('oracle/adapter/deadline.rs').read_text().rstrip())
    src = splice(src, '    fn take_revision(&mut self)', '    fn open(&mut self,',
                 Path('oracle/adapter/revision.rs').read_text() + '\n')
    src = splice(src, '    pub fn open_kept_for_account(', '    /// The refusal of the last resize',
                 Path('oracle/adapter/resources.rs').read_text() + '\n' +
                 Path('oracle/adapter/launch.rs').read_text() + '\n')
    src = splice(src, '        let routed = ROUTES && self.plan.router.is_some();',
                 '    fn record_with_arrival(', Path('oracle/adapter/open.rs').read_text() + '\n')
    src = splice(src, '    fn open_kept(&mut self,', '\n}\n\n#[cfg(test)]\nmod seed_tests;', Path('oracle/adapter/open_kept.rs').read_text() + '''
    fn take_kept(&mut self) -> Option<Vec<u8>> {
        let mut dirty = [u8::from(self.kept.as_ref().is_some_and(|store| store.dirty))];
        match ce_bindings::ce_take_kept(DATA, self.kept.is_some(), &mut dirty).unwrap() {
            0 => None,
            1 => {
                let store = self.kept.as_mut().unwrap();
                store.dirty = dirty[0] != 0;
                Some(ce_image::encode(&store.image))
            }
            other => panic!("bad image action {other}"),
        }
    }
''')
    from . import shell
    path.write_text(shell.install(src, path.parent, replace))
