"""Install core-route's own Plan and Refusal projections in the overlay."""
from pathlib import Path
import json
import re
import shutil
import ce_providers


def install(src):
    base = Path('vendor/engine/core-route/oracle/adapter')
    target = src / 'ce_route'
    target.mkdir(exist_ok=True)
    shutil.copy(base / 'wire.rs', target / 'wire.rs')
    # The upstream resolver maps the fix bytes back to a borrowed literal.
    # Generate the same literal set from our declaration closure.
    literals = sorted(set(re.findall(r'b"([^"\\]*)"', ce_providers.canonical())))
    (target / 'fixes.rs').write_text('pub const LITERALS: &[&str]=&' + json.dumps(
        literals, ensure_ascii=False) + ';\n')
    adapter = (base / 'lib.rs').read_text()
    start = adapter.index('fn bytes(')
    stop = adapter.index('pub fn check_open_patterns(')
    (src / 'ce_route.rs').write_text('''mod fixes;
mod wire;
use ce_bindings as k;
use exact_location::{Reason, Refusal};
use exact_plan::Plan;
use wire::Wire;
''' + adapter[start:stop])
