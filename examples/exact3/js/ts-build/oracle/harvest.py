import os, sys, subprocess
from pathlib import Path
root=Path(os.environ['RUST_TREE'])/'js/ts-build'
tmp=Path(os.environ['TMPDIR'])
def extract(file,name):
    text=(root/file).read_text()
    a=text.index("fn "+name+"(")
    return text[a:text.index("\n}",a)+2]+"\n"
body=Path('oracle/env.rs').read_text()
for name in ('define_args_are_mode_specific_sorted_json_literals','public_env_bounds_and_replacement_are_atomic','seeded_public_env_refuses_reserved_bare_process_and_invalid_keys'):
    body+=extract('tests/seeded.rs' if name.startswith('seeded') else 'src/tests.rs',name)
(tmp/'env.rs').write_text('use exact_js_ts_build as reference;\n'+body)
