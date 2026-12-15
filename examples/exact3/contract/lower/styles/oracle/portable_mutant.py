"""Audit a single source in a temporary copy using its Rust fixture families."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile

from check import body_code, oracle, prefix_code, replay, tests

families = {
    'atom_form': ['atom_form'],
    'atom_faces': ['atom_faces'],
    'atom_names': ['atom_names'],
    'atom_scope': ['atom_scope'],
    'atom_finish': ['atom_finish'],
    'atom_style': ['atom_style'],
    'atom_store': ['atom_store'],
    'atom_json': ['atom_json', 'atom_publish'],
    'atom_paint': ['atom_paint'],
    'atom_registry': ['atom_registry'],
    'decor_registry': ['decor_registry'],
    'decor_json': ['decor_json'],
    'decor_bind': ['decor_bind'],
    'decor_table': ['decor_table'],
    'paint': ['paint'],
    'fields': ['atoms', 'decorations', 'scheme'],
    'words': ['atom', 'short'],
    'class': ['axes'],
    'absolute': ['absolute'],
    'class_single': ['class_single'],
    'class_select': ['class_select'],
    'class_pairs': ['class_pairs'],
    'class_merge': ['class_merge'],
    'class_cover': ['class_cover'],
    'class_check': ['class_check'],
    'class_index': ['class_index'],
    'class_project': ['class_project'],
    'class_defaults': ['class_defaults'],
    'shorthands': ['rows', 'long', 'trim'],
    'branches': ['branches'],
    'computed': ['computed','possibilities'],
    'vertical': ['vertical'],
    'timeline': ['timeline'],
    'font': ['font','font_clear'],
    'decoration': ['decoration'],
    'state_choices': ['state_choices'],
    'state_parts': ['state_parts'],
    'state_route': ['state_route'],
    'state_fold': ['state_fold'],
    'shorthand_bind': ['shorthand_bind'],
    'style_values': ['style_values','style_family'],
    'component': ['component'],
    'border': ['border'],
    'state_order': ['state_order'],
    'state_conditions': ['state_conditions'],
    'state_place': ['state_place'],
    'state_choose': ['state_choose'],
    'state_press': ['state_press'],
    'fold_budget': ['budget','budget_new','budget_message'],
    'fold_math': ['fold_math'],
    'fold_values': ['fold'],
    'fold_scope': ['fold'],
    'fold': ['fold'],
    'columns': ['columns','column_long'],
    'trim_policy': ['trim_policy'],
    'text_box': ['text_box'],
    'literals': ['literals','portable'],
    'template': ['template'],
    'sides': ['sides', 'side_arm'],
    'lengths': ['px','line_width','measure'],
    'type_bindings': ['type_bindings'],
    'stacks': ['stacks'],
    'named': ['named'],
    'faces': ['faces', 'named'],
    'type_tokens': ['type_rows', 'faces'],
    'keyframes': ['tokens'],
    'states': ['press', 'row_name', 'target', 'state', 'lint', 'value'],
}
assert set(families) == {Path(f).stem for f in (oracle.parent/'sources.txt').read_text().splitlines()}
cases = tests((oracle/'vectors.tsv').read_text())
assert set(cases) == {name for names in families.values() for name in names}
suite = prefix_code()+body_code()+replay({k: cases[k] for k in families[sys.argv[1]]})
suite = suite.replace('pub fn test_cl_styles_', '@export_abi\npub fn test_cl_styles_')
names = re.findall(r'^(?:pub )?fn (test_\w+)\(',suite,re.M)
assert names
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    (Path(work)/'suite.lsrk').write_text(suite)
    subprocess.run([os.environ['LASER'],'build','suite.lsrk','--target=wasm32',
                    '--dev','--lean',*[arg for name in names for arg in
                                     ('--wasm-export','laser_'+name)]],
                   cwd=work,check=True)
    subprocess.run(['node',oracle/'wasm.js',str(len(names))],cwd=work,check=True,timeout=30)
