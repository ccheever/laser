"""Perturb successful K output in a private copy of the compiled encode adapter."""
from pathlib import Path
import shutil

def check(run,work,original,src):
    # Keep the actual overlaid file, including the generated quad constants.
    shutil.copyfile(original/'encode.rs',work/'rust_encode.rs')
    shutil.copyfile(src/'encode.rs',work/'live_encode.rs')
    shutil.copyfile(src/'quad.rs',work/'quad.rs')
    shutil.copyfile(Path(__file__).with_suffix('.rs'),work/'encode_flow.rs')
    raw=(work/'abi/g2.rs').read_text()
    edits={
        'g2_uv':'dst[crate::index()] ^= 1;',
        'g2_encode_payload':'dst[crate::index()] ^= 1;',
        'g2_word':'out_ret ^= 1 << crate::index();',
        'g2_alpha':'out_ret = if out_ret == 0 { 204 } else { 0 };',
    }
    for name,edit in edits.items():
        start=raw.index('pub fn '+name+'(')
        end=raw.index('    Ok(out_ret)',start)
        assert 'laser_'+name+'(' in raw[start:end] and 'from_status(st)?' in raw[start:end]
        raw=raw[:end]+f'    if crate::called("{name}") {{ {edit} }}\n'+raw[end:]
    (work/'encode_abi.rs').write_text(raw)
    run('rustc','--edition=2021','-O','encode_flow.rs','-Lnative=.','-lstatic=g2','-o','encode_flow')
    fields=['uv_changes','fallback_rejected','payload_bytes','word_bits','alpha_results']
    counts=list(map(int,run('./encode_flow').split()))
    assert len(counts)==len(fields) and min(counts)>0 and counts[0]==counts[1]
    return dict(zip(fields,counts))
