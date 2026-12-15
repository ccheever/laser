from pathlib import Path

oracle=Path('patch/oracle')

def install(grid):
    src=grid/'src/simple_inline'
    env=(oracle/'adapter/patch_env.rs').read_text()+'\n'+(oracle/'env_inputs.rs').read_text()
    (src/'patch_env.rs').write_text(env)
    patch=src/'patch.rs'
    patch.write_text((oracle/'adapter/patch.rs').read_text()+'\n'+(oracle/'inputs.rs').read_text())
