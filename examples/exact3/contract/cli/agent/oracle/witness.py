"""Instrument only the generated test bindings, leaving the Cargo adapter untouched."""
from pathlib import Path


def install():
    link = Path('link.rs').read_text()
    for module, hooks in {
        'routes': {'manifest_start': 'accepted("start", out_ret);'},
        'agent_manifest': {
            'append_tool': 'accepted("commit", out_ret);',
            'manifest_finish': 'accepted("finish", out_ret);',
            'prepare_face': '''accepted("prepare", out_ret);
    if out_ret <= -10 { crate::witness::answer(true, &mut err[..(-10-out_ret) as usize]); }''',
        },
        'manifest_value': {
            'manifest_hash': 'answer(false, &mut dst[..out_ret as usize]);',
        },
    }.items():
        original = f'abi/{module}.rs'
        observed = f'observed_{module}.rs'
        link = link.replace(original, observed)
        text = Path(original).read_text()
        for name, hook in hooks.items():
            pos = text.index(f'pub fn cli_{name}(')
            end = text.index('\n}', pos)
            body = text[pos:end]
            assert body.count('LaserError::from_status(st)?;') == body.count('Ok(out_ret)') == 1
            if name == 'manifest_hash':
                hook = 'if out_ret >= 0 { crate::witness::'+hook+' }'
            else:
                hook = 'crate::witness::'+hook
            text = text[:pos]+body.replace('Ok(out_ret)', hook+'\n    Ok(out_ret)')+text[end:]
        Path(observed).write_text(text)
    Path('manifest_link.rs').write_text(link)

if __name__ == "__main__":
    install()
