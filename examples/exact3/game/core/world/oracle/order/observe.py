"""Observe dense.rs in the original two order tests, preserving their assertions."""
from pathlib import Path
import os
import shutil

tests = Path(os.environ['RUST_TREE']) / 'game/core/tests'
here = Path(__file__).parent
source = (tests/'dense.rs').read_text()
for old, new in [
    ('let mut carried = 0u32;', '''let mut observation = CountTrace::new(CARRIED);
        let mut carried = 0u32;'''),
    ('count.0 = match CARRIED {', '''let before = count.0;
                    count.0 = match CARRIED {'''),
    ('''                    };
                }
            });
    }
}''', '''                    };
                    observation.row(step.0, before, count.0);
                }
            });
        TRACES.with(|log| log.borrow_mut().push(observation));
    }
}'''),
    ('first_order_dependence(&a, &b, &script).is_some()',
     'observe(&a, &b, &script, seed, fault.is_some())'),
]:
    assert source.count(old) == 1, old
    source = source.replace(old, new)
Path('dense.rs').write_text(source + '\n' + (here/'record.rs').read_text())
Path('dense').mkdir()
shutil.copyfile(tests/'dense/twins.rs', 'dense/twins.rs')
