"""Install the face and projection adapters into the isolated Cargo tree."""
from pathlib import Path

here = Path(__file__).resolve().parent
modules = ('faces','web','mcp','routes','agent_manifest','commit','web_rows')
bindings = ('faces','web','mcp','projection','manifest_value','routes','agent_manifest','commit','web_rows')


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
            code = original[:original.index('use std::collections::')]
            code += 'use std::collections::BTreeMap;\nuse serde_json::Value;\n'
            code += original[original.index('/// Canonical build-time'):original.index('impl RouteEntry {')]
            code += (here/'build.rs').read_text()
            code += (here/'project.rs').read_text()
            code += (here/'json.rs').read_text()
        (dest/name).write_text('// '+digest+'\n'+code)
