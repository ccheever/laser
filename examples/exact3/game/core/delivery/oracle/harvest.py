"""Add read-only observation points to the fixture build in scratch."""
from pathlib import Path
import shutil
import sys

src = Path(sys.argv[1]) / 'game/core/src'
shutil.copyfile(Path(__file__).with_name('trace.rs'), src / 'trace.rs')
with (src / 'lib.rs').open('a') as f:
    f.write('\nmod trace;\n')


def replace(file, anchor, code):
    path = src / file
    text = path.read_text()
    assert text.count(anchor) == 1, anchor
    if src.parents[2].name == 'integrated':
        code = code.replace('outbox.borrow().digest', 'outbox.borrow().digest()')
    path.write_text(text.replace(anchor, code))


take = 'let (messages, cues) = self.world.outbox.get_mut().take(confirmed);'
replace('sim.rs', take, take + '\n        crate::trace::take(confirmed, self.emitted_digest(), &messages, &cues);')
replace('world.rs', 'self.outbox.borrow_mut().message(message);', '''
        let before = self.outbox.borrow().digest;
        self.outbox.borrow_mut().message(message.clone());
        crate::trace::emit(1, before, self.outbox.borrow().digest, 0, &message);''')
replace('world.rs', 'let key = self.outbox.borrow_mut().cue(', '''
        let observed = data::encode(&payload);
        let before = self.outbox.borrow().digest;
        let key = self.outbox.borrow_mut().cue(''')
replace('world.rs', 'work.add(Count::CueSteps, steps);', '''
        crate::trace::emit(2, before, self.outbox.borrow().digest, steps,
                           &crate::Cue { key, payload: observed });
        work.add(Count::CueSteps, steps);''')
replace('world.rs', '            data::encode(&payload),', '            observed.clone(),')
