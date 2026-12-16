"""Contract independent of the installed overlay and the observed call mask."""
from collections import Counter
import re

REQUIRED = {
    'sim.rs': Counter('''gc_history_admit gc_history_decode gc_history_delivery_gate gc_history_mail_plan gc_history_scope
        gc_history_effect gc_history_effect gc_history_effect gc_history_effect
        gc_history_encode gc_history_frame gc_history_preview gc_history_preview
        gc_history_publish gc_history_steps gc_history_whole gc_sim_confirm
        gc_sim_confirmed_through'''.split()),
    'checkpoints.rs': Counter('''gc_history_apply_next gc_history_apply_next
        gc_history_charge gc_history_keep_input gc_history_restore_check
        gc_history_restore_input gc_history_same_view'''.split()),
    'sim/types.rs': Counter('''gc_history_display gc_history_display_piece
        gc_history_identity_read gc_history_identity_write gc_history_identity_shape
        gc_history_fragment gc_history_equal gc_history_successor'''.split()),
}
ENTRIES = sorted({entry for names in REQUIRED.values() for entry in names})
EXAMPLE = 'gc_physics_baseline'


def verify(path, source):
    actual = Counter(re.findall(r'\b(?:k|crate::history)::(gc_\w+)\(', source))
    expected = REQUIRED[path]
    if actual != expected:
        raise ValueError(f'{path} missing {expected-actual}, unexpected {actual-expected}')


def check_installation(src):
    # Exercise the guard by taking one substitution out at a time. This
    # includes the stock Sim::confirm regression, independently of audit.py.
    for path, names in REQUIRED.items():
        text = (src / path).read_text()
        verify(path, text)
        for name in names:
            try:
                verify(path, text.replace(name + '(', 'rust_body(', 1))
            except ValueError as ex:
                if name not in str(ex):
                    raise
            else:
                raise AssertionError(f'accepted missing {path} binding {name}')
