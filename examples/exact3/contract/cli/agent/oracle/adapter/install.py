"""Install the face and projection adapters into the isolated Cargo tree."""
from pathlib import Path

here = Path(__file__).resolve().parent
modules = ('faces','web','mcp')
bindings = ('faces','web','mcp','projection','manifest_value')


def install(tree, source, digest):
    dest = tree/'contract/cli/src'
    for name in ('agent_manifest.rs','faces.rs','lib.rs'):
        original = (source/'contract/cli/src'/name).read_text()
        assert (dest/name).read_text()==original
        if name=='faces.rs':
            assert '#[cfg(test)]' not in original
            code = (here/name).read_text()
        elif name=='lib.rs':
            code = original + '\nmod agent_transport;\n'
            (dest/'agent_transport.rs').write_text((here/'transport.rs').read_text())
        else:
            assert '#[cfg(test)]' not in original
            code = original[:original.index('impl RouteEntry {')]
            code += original[original.index('pub fn agent_manifest('):original.index('/// Filter an')]
            code += original[original.index('fn rfc6570_template('):original.index('fn collect_schema_titles(')]
            code += (here/'project.rs').read_text()
            code += (here/'json.rs').read_text()
        (dest/name).write_text('// '+digest+'\n'+code)
