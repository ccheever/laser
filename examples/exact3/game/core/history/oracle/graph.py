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
    project = runpy.run_path(str(core / 'oracle/shared.py'))['data_module']
    for name in ('diagnostics', 'shapes', 'values'):
        sibling = work / (name + '.lsrk')
        sibling.write_text(project(sibling, sibling.read_text()))
    for script in ('wire_provider.py', 'shape.py', 'save_provider.py', 'mail_provider.py',
                   'paths_provider.py', 'identity_provider.py', 'describe_provider.py', 'roots_provider.py', 'capture_provider.py', 'rigslot_provider.py', 'bake_provider.py', 'loadcontent_provider.py', 'maker_provider.py', 'seal_provider.py', 'loadhook_provider.py'):
        subprocess.run([sys.executable, core / 'oracle/base' / script, core], cwd=work, check=True)
    # Describe and Seal both use Content's hash internally.
    desc = work / 'describe_ops.lsrk'
    desc.write_text(desc.read_text().replace('pub fn gc_content_hash(', 'fn gc_content_hash('))
    # Load and Make share the same Work record and resolver. Project
    # their existing Content definitions once for this combined graph.
    maker = work / 'maker.lsrk'
    maker.write_text(maker.read_text().replace('maker_ops.lsrk', 'loadcontent_ops.lsrk'))
    load = work / 'loadcontent_ops.lsrk'
    text = load.read_text()
    for symbol in ('gc_content_gate', 'gc_content_resolve'):
        text = text.replace('\nfn ' + symbol + '(', '\npub fn ' + symbol + '(')
    private_symbols = runpy.run_path(str(core / 'oracle/shared.py'))['private_symbols']
    load.write_text(private_symbols(load, text, re.findall(r'^record (\w+)', text, re.M)))
    for name in ('gdr_fields', 'gdr_codec'):
        sibling = work / (name + '.lsrk')
        text = sibling.read_text()
        names = re.findall(r'^(?:fn|record|const) (\w+)', text, re.M)
        sibling.write_text(private_symbols(sibling, text, names))
    # As in the lead's Data projection, keep private helper records
    # local to the generated parser (in particular its GDReader).
    parser = work / 'save_parser.lsrk'
    body = parser.read_text()
    private = re.findall(r'^record (\w+):', body, re.M)
    parser.write_text(private_symbols(parser, body, private))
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
                m[0] for m in blocks if m[1] in {'gd_fnv', 'gd_fnv1a', 'gd_shape_encode', 'GD_NONE', 'base_scalar', 'base_validate', 'gd_utf8'})
            text = text.replace('pub fn base_', 'fn base_')
        else:
            text = re.sub(r'^pub fn (?!gd_(?:boundary|describe|inspect|put)\()', 'fn ', text, flags=re.M)
        path.write_text(text)
    # The published root and resource providers project History itself.
    # Mail and roots must agree on one Span and Tick in this graph.
    mail = work / 'mail_ops.lsrk'
    mail.write_text('from "root_ops.lsrk" import GcTick, GcSpan\n' +
                    re.sub(r'^pub record Gc(?:Tick|Span):\n(?:\t.*\n)+', '', mail.read_text(), flags=re.M))
    sender = work / 'mail.lsrk'
    sender.write_text('from "root_ops.lsrk" import GcTick, GcSpan\n' +
                      sender.read_text().replace('GcTick, GcEntity, GcSpan,', 'GcEntity,'))
    extra = edge_cases((group / 'oracle/edges.txt').read_text())
    extra += replay((group / 'oracle/vectors.txt').read_text())
    source = production(core, group, extra, graph=True)
    # Resolve the aggregate's duplicate public codec calls against
    # their defining sibling, including the diagnostic in vendor/wire.
    source = re.sub(r'^(?:@export_abi\n)?pub fn gd_(?:describe|put)\(.*\n(?:\t.*\n|\n)*', '', source, flags=re.M)
    for name in ('root_ops', 'capture_ops', 'identity_ops'):
        # Resolve all local users against the same published declarations.
        provider = (work / (name + '.lsrk')).read_text()
        names = re.findall(r'^pub (?:record|fn) (\w+)', provider, re.M)
        for symbol in names:
            source = re.sub(r'^(?:@export_abi\n)?(?:pub )?(?:record|fn) ' + symbol +
                            r'\b.*\n(?:\t.*\n|\n)*', '', source, flags=re.M)
        used = [sym for sym in names if sym == 'GcHistoryIdentityRead' or re.search(r'\b' + sym + r'\b', source)]
        source = f'from "{name}.lsrk" import ' + ', '.join(used) + '\n' + source
    (work / 'graph.lsrk').write_text(source)
    return native.parity(core, work, laser, 'graph.lsrk')


if __name__ == '__main__':
    group = Path(__file__).resolve().parents[1]
    work = Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR']))
    print(work)
    print(check_graph(group.parent, group, work, os.environ['LASER']))
