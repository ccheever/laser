"""Force multi-loan transfer on the small, unchanged Rust fixtures."""
from pathlib import Path
import harvest

def verify(tmp,root):
    app=root/'engine/core-engine/src/app'
    cases=root/'engine/core-engine/tests/multi_window_1212.rs'
    fields=app/'fields.rs'
    nav=app/'navigation.rs'
    before={p:p.read_text() for p in (fields,nav)}
    try:
        fields.write_text(before[fields].replace('u32::MAX as usize - offset','16 - offset'))
        nav.write_text(before[nav].replace('> PAGE','> 16'))
        values,result=harvest.from_cargo(tmp,root,cases)
        expected=Path('oracle/vectors.tsv').read_text()
        for i,(want,got) in enumerate(zip(expected.splitlines(),values.splitlines())):
            assert want==got,(i,want,got)
        assert values==expected
        required={'ce_windows_wire_read','ce_windows_wire_write','ce_windows_wire_text',
                  'ce_windows_pairs','ce_windows_digest_step','ce_windows_wire_next'}
        assert required<=set(result['reference_calls'])
        return dict(**result,records=len(values.splitlines()),threshold=16)
    finally:
        for p,src in before.items():
            p.write_text(src)
