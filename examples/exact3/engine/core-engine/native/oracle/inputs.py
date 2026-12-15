"""Supply typed properties and the admission scene in the generated run only."""
from contextlib import contextmanager
from pathlib import Path
from overlay import root,original

@contextmanager
def inputs():
    scene=Path('scene/src/lib.rs')
    columns=Path('engine/core/src/scene_delta_columns.rs')
    props=Path('engine/core/src/scene_delta_properties.rs')
    sources={p:(original/p).read_text() for p in (scene,columns,props)}
    try:
        assert sources[scene].count('"/scene-typography.rs"')==1
        (root/scene).write_text(sources[scene].replace('"/scene-typography.rs"','"/scene-admission.rs"'))
        (root/columns).write_text(sources[columns]+'\n'+Path('oracle/inputs.rs').read_text())
        (root/props).write_text(sources[props]+"""
pub(super) fn ce_input(fields: Retained) -> Properties {
    Properties(Some(Pool::default().put(fields).unwrap()))
}
""")
        yield
    finally:
        for file,source in sources.items():
            (root/file).write_text(source)
