"""Recheck the providers used by the remaining paths in this group."""
from pathlib import Path
import os
import re
import subprocess

here = Path(__file__).resolve().parent
exact = here.parents[3]
cli = here.parents[1]
kernel = exact / 'kernel/style'
for path, calls in [
    (cli/'driver/compile.lsrk', ('cli_compile','cli_compile_path_all_warned')),
    (cli/'driver/properties.lsrk', ('cli_tests',)),
    (kernel/'shared/linked/theme.lsrk', ('ks_theme_bind', 'ks_theme_restore')),
    (kernel/'shared/linked/computed.lsrk', ('ks_style_node_ref_lend','ks_style_node_ref_computed_row')),
    (exact/'layout/api/shared/layout_job.lsrk', ('la_layout_start', 'la_layout_poll')),
]:
    for name in calls:
        match = re.search(r'^pub fn '+name+r'\(.*',path.read_text(),re.M)
        assert match, (name,path)
        print(path.relative_to(exact),match[0])

# A new definition of the named setter warrants replacing the remaining
# Rust call. Check the actual provider before testing the minimal caller.
name = 'ks_style_tree_set_root_font_size'
assert name in (kernel/'README.md').read_text()
for path in kernel.rglob('*.lsrk'):
    if re.search(r'^(?:pub )?fn '+name+r'\(', path.read_text(), re.M):
        raise SystemExit(f'Revisit root font installation using {path}')
result = subprocess.run([os.environ['LASER'],'check','mod.lsrk'],cwd=here,
                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,text=True)
print(result.stdout,end='')
assert result.returncode and name in result.stdout
