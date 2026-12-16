from pathlib import Path
import os

def route(work, run):
    # Same private join as exact-route, using the current base snapshot.
    text=Path("vendor/base/007/text.lsrk").read_text()
    body=text[text.index("pub fn base_scalar("):text.index("// Case data")]
    parts=[body.replace("pub fn ","fn ").replace("@export_abi\n","").expandtabs(2)]
    for name in "geometry values codec vendor/location/store vendor/location/url location table index chain router project runner api".split():
        # Use the same location source as the pages overlay.
        src=(Path('.') if name.startswith('vendor/location/') else Path('vendor/route'))/(name+'.lsrk')
        parts.append(src.read_text())
    source=work/'pagesroute.lsrk'
    source.write_text('\n'.join(parts))
    run(os.environ['LASER'],'build',source,'--release','--lean','--emit-abi',work,
        '--static-lib',work/'libpagesroute.a')

def records(work,run):
    # Use the records group's own join with its unchanged dependency closure.
    import sys
    src=work/'pagesrecords.lsrk'
    run(sys.executable,'-B','-c',
        'import sys;sys.path.insert(0,"oracle");from join import join,stage;from pathlib import Path;'
        'stage(Path(sys.argv[1]),join(sorted(Path(".").glob("*.lsrk"))))',
        src,cwd='../records')
    # The pages graph already exports the common base symbols.
    src.write_text(src.read_text().replace('pub fn base_', 'fn base_'))
    run(os.environ['LASER'],'build',src,'--release','--lean','--emit-abi',work,
        '--static-lib',work/'libpagesrecords.a')


def inputs(work,run):
    # Import the actual routespec analyzer, independently of its JS writer.
    owner=Path('../routespec')
    names=['rows.lsrk','vendor/plan/plan_code_layout.lsrk','flow.lsrk','url_inputs.lsrk']
    parts=['from "text.lsrk" import base_validate']+[(owner/n).read_text() for n in names]
    src=work/'pagesinputs.lsrk'
    src.write_text('\n'.join(parts))
    run(os.environ['LASER'],'build',src,'--release','--lean','--emit-abi',work,
        '--static-lib',work/'libpagesinputs.a')
