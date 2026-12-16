"""Instrument the call boundary, keeping fixtures, actions and assertions at the pin."""
from pathlib import Path
import os
import re
import shutil

rust = Path(os.environ["RUST_TREE"])
case = rust / "contract/cli/tests/it/asset_paths.rs"
code = case.read_text()
names = re.findall(r"^#\[test\]\nfn (\w+)\(\)", code, re.M)
assert len(names) == code.count("#[test]") == 13
code = code.replace("#[test]\nfn ", "pub fn ").replace("contract::", "crate::capture::")
code = code.replace('include_bytes!("../../../',f'include_bytes!("{rust}/contract/')
Path('asset_paths.rs').write_text(code)
calls = ',\n'.join(f'("{name}",asset_paths::{name})' for name in names)
Path('asset_names.rs').write_text('&['+calls+']')
# The pinned literal iterator, SVG recognizer and host projections are private.
# Expose those functions in the oracle only. The actual calls link libcontract.
lower = rust / "contract/lower/src"
code = (lower/"bundled.rs").read_text()
for name in ['sources','raster','svg_path']:
    assert code.count(f'fn {name}(')==1
    code=code.replace(f'fn {name}(',f'pub fn {name}(')
Path('bundled.rs').write_text(code)
code = (lower/"symbols.rs").read_text()
start=code.index('pub(crate) fn constant(')
Path('symbols.rs').write_text('use contract_syntax::{Expr, TemplatePart};\n'+code[start:code.index('\n}',start)+2])
code = (lower/"icons.rs").read_text()
start=code.index('struct Target {')
end=code.index('\n}',code.index('pub(crate) fn targets('))+2
Path('targets.rs').write_text('use std::path::Path;\npub '+code[start:end])
vendor = Path(__file__).resolve().parents[2]/'vendor'
for name in ['cursor','checksum']:
    shutil.copyfile(vendor/f'base/{name}.lsrk', name+'.lsrk')
shutil.copyfile(vendor.parent/'shared/source_graph.lsrk','source_graph.lsrk')
# Keep whole provider functions. Follow lower/assets/oracle/join.py for
# indentation and retain only imports the selected functions consume.
body = (vendor/'contract/lower/assets/bundled.lsrk').read_text()
svg = (vendor/'host/svg-file/text.lsrk').read_text()
targets = (vendor/'contract/lower/assets/targets.lsrk').read_text()
properties = (vendor/'contract/lower/assets/svg_property.lsrk').read_text()
foundation = (vendor/'contract/lower/foundation/bytes.lsrk').read_text()
# The plan owner certifies no_alloc with base_validate visible in the
# same unit. Keep that proof boundary when the other clients import it.
plan = ['base/text.lsrk','plan/semantics/paths.lsrk']
Path('text.lsrk').write_text('\n'.join((vendor/f).read_text() for f in plan))
units = [
    'from "text.lsrk" import plan_is_portable_asset_path',
    'from "checksum.lsrk" import base_fnv64',
    'from "json.lsrk" import base_unquote',
    'from "pull.lsrk" import base_pull',
    foundation.replace('from "text.lsrk" import base_find\n',''),
    svg[:svg.index('fn svg_end(')],
    svg[svg.index('fn svg_find('):svg.index('fn svg_ascii_space(')],
    targets[:targets.index('@export_abi\npub fn cl_icons_shipped_targets(')],
    properties[:properties.index('fn cl_assets_trim(')],
    body[:body.index('// Node rows have four words')],
    body[body.index('// Each observation has a source kind'):],
]
Path('asset_provider.lsrk').write_text('\n'.join(units).expandtabs(2))
