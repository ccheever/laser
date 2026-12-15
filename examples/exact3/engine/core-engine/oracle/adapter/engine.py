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
    queue: [u32; 68],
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
            records: Vec::new(),
            spent_wakes: Vec::new(),
        }
    }

''')
    src = replace(src, 'self.activity == SessionActivity::Suspended',
                  'k::ce_lifecycle_suspended(&self.queue).unwrap()')
    src = replace(src, 'self.presented = true;',
                  'assert!(k::ce_lifecycle_presented(&mut self.queue, true).unwrap());', 2)
    src = replace(src, 'self.presented |= verdict == Verdict::Accepted;',
                  'assert!(k::ce_lifecycle_presented(&mut self.queue, verdict == Verdict::Accepted).unwrap());')
    src = splice(src, '        if self.engine.lifecycle_session() != session', '    fn reply(', '''
        match k::ce_lifecycle_refuse(self.engine.lifecycle_session(), session).unwrap() {
            8 => Verdict::WrongSession,
            258 => self.record(input, Verdict::Suspended),
            other => panic!("bad refusal {other}"),
        }
    }

''')
    src = splice(src, '                if firing.step.is_some_and', '            }\n        }\n        result', '''
                loop {
                    let need = k::ce_lifecycle_spend(
                        &mut self.spent_wakes,
                        firing.arm.owner,
                        firing.step.is_some_and(|step| step.scheduled_ms.is_some()),
                        turn.verdict == Verdict::Accepted,
                        turn.verdict == Verdict::CommitRefused,
                    ).unwrap();
                    match need {
                        0 => break,
                        u32::MAX => panic!("invalid wake store"),
                        n => self.spent_wakes.resize(n as usize, 0),
                    }
                }
''')
    src = splice(src, '        if verdict == Verdict::OwnerGone', '            Verdict::Consumed', '''
        if k::ce_lifecycle_consumed(&self.spent_wakes, owner.unwrap_or_default(),
            owner.is_some(), verdict == Verdict::OwnerGone).unwrap() {
''')
    src = splice(src, '    fn reconcile_posted_events(', 'impl<E: CoreLifecycle, P: LifecyclePublisher<E>> Engine for',
                 Path('oracle/adapter/lifecycle.rs').read_text() + '\n')
    src = splice(src, '    fn run(&mut self) -> Verdict {', '    fn sync(&mut self,', '''
    fn run(&mut self) -> Verdict {
        self.run_next()
    }
''')
    path.write_text(src)


def install(package):
    lifecycle(package / 'src/lifecycle.rs')
    path = package / 'src/lib.rs'
    src = replace(path.read_text(), 'use alloc::collections::VecDeque;',
                  Path('oracle/adapter/queue.rs').read_text())
    src = replace(src, 'queue: VecDeque<QueuedInput>', 'queue: InputQueue')
    src = replace(src, 'queue: VecDeque::new()', 'queue: InputQueue::new()')
    src = replace(src, '(links.property_mask & allow_mask) & !TABS | tabs(&plan)',
                  'ce_bindings::ce_link_mask(links.property_mask, allow_mask, TABS, tabs(&plan)).unwrap()')
    src = splice(src, '    fn retire_step(&mut self) -> bool {', '\n}\n\nimpl<const EDITS:', '''
    fn retire_step(&mut self) -> bool {
        let mut prior = 0;
        let mut ready = false;
        loop {
            prior = ce_bindings::ce_retire_step(
                prior, self.session.is_some(), self.closed.is_some(), ready
            ).unwrap();
            match prior {
                1 => self.retired = true,
                2 => {
                    let retired = self.take_layout_retirement();
                    self.session = None;
                    self.closed = retired;
                }
                3 => ready = self.closed.as_mut().unwrap()(),
                4 => self.closed = None,
                5 => return true,
                6 => return false,
                other => panic!("bad retirement action {other}"),
            }
        }
    }
''')
    src = splice(src, '        #[cfg(not(exact_core_no_std))]\n        {\n            let is_shown =',
                 '        if let Some(refused) = self.refused_at_posting', '''
        let shown = matches!(&event, Event::Shown { .. });
        #[cfg(exact_native)]
        let (shown, native, submit, nested) = (
            shown || matches!(&event, Event::Native { .. }),
            self.view.sites.submit,
            matches!(&event, Event::Submit { .. }),
            matches!(&event, Event::Shown{input,..} if matches!(input.as_ref(), Event::Submit{..})),
        );
        #[cfg(not(exact_native))]
        let (native, submit, nested) = (false, false, false);
        #[cfg(not(exact_core_no_std))]
        let (captured, raw) = (self.receiver.captured, self.refuses_raw_clock(&event));
        #[cfg(exact_core_no_std)]
        let (captured, raw) = (false, false);
        match ce_bindings::ce_post_gate(captured, shown, native, submit, nested, raw).unwrap() {
            0 => {}
            3 => return self.enqueue(event, false, false),
            5 => return Verdict::AppRefused,
            8 => return Verdict::WrongSession,
            other => panic!("bad post action {other}"),
        }
''')
    src = replace(src, 'if blocked || (ROUTES && want.is_some_and(|w| self.back_top_visit() != Some(w))) {',
                  '''let top = self.back_top_visit();
            if ce_bindings::ce_back_dropped(blocked, ROUTES, want.is_some(),
                want.unwrap_or_default(), top.unwrap_or_default(), top.is_some()).unwrap() {''')
    path.write_text(src)
