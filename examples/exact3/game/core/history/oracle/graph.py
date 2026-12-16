"""Compile the History oracle with the actual public, cross-file providers."""
from pathlib import Path
import os
import subprocess
import tempfile
import sys
import shutil
import re
import runpy
import native
from join import production, parts
from edges import replay as edge_cases
from replay import replay


def check_graph(core, group, work, laser):
    for provider in parts(core / 'shared'):
        # Laser requires regular siblings. Stage only the exact published modules
        # in this temporary build. There is no group-owned provider copy.
        shutil.copyfile(provider, work / provider.name)
    # Diagnostics carries its own private GDReader. The K graph rejects
    # a collision with the public codec record even for private types.
    # Apply the same private symbol prefix as the lead's aggregate join.
    diagnostics = work / 'diagnostics.lsrk'
    project = runpy.run_path(str(core / 'oracle/shared.py'))['data_module']
    diagnostics.write_text(project(diagnostics, diagnostics.read_text()))
    for script in ('wire_provider.py', 'shape.py'):
        subprocess.run([sys.executable, core / 'oracle/base' / script, core], cwd=work, check=True)
    # These generated siblings share vendored dependencies with the
    # aggregate. Only export the root ABI once in this graph.
    for name in ('data_shape.lsrk', 'data_codec.lsrk'):
        path = work / name
        text = path.read_text().replace('@export_abi\n', '')
        if name == 'data_shape.lsrk':
            # Shape needs only FNV and the shape writer. Its lower-level
            # writer and GDReader already belong to the codec sibling.
            blocks = re.finditer(r'^(?:pub )?(?:fn|const) (\w+).*\n(?:\t.*\n|\n)*', text, re.M)
            text = 'from "data_codec.lsrk" import gd_put\n' + ''.join(
                m[0] for m in blocks if m[1] in {'gd_fnv', 'gd_fnv1a', 'gd_shape_encode', 'GD_NONE'})
        else:
            text = re.sub(r'^pub fn (?!gd_(?:boundary|describe|inspect|put)\()', 'fn ', text, flags=re.M)
        path.write_text(text)
    extra = edge_cases((group / 'oracle/edges.txt').read_text())
    extra += replay((group / 'oracle/vectors.txt').read_text())
    source = production(core, group, extra, graph=True)
    # Resolve the aggregate's duplicate public codec calls against
    # their defining sibling, including the diagnostic in vendor/wire.
    source = re.sub(r'^(?:@export_abi\n)?pub fn gd_(?:describe|put)\(.*\n(?:\t.*\n|\n)*', '', source, flags=re.M)
    (work / 'graph.lsrk').write_text(source)
    return native.parity(core, work, laser, 'graph.lsrk')


if __name__ == '__main__':
    group = Path(__file__).resolve().parents[1]
    work = Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR']))
    print(work)
    print(check_graph(group.parent, group, work, os.environ['LASER']))
