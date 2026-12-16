"""Keep the crate tests' source inputs and assertions in the vector run."""
from pathlib import Path
import os
import re
import shutil

src = Path(os.environ['RUST_TREE'])/'contract/cli'
here = Path(__file__).parent
cases = (src/'tests/it/agent_manifest.rs').read_text()
names = re.findall(r'#\[test\]\s*fn (\w+)\(',cases)
assert names
cases = cases.replace('#[test]','').replace('const APP_SOURCE:', 'pub const APP_SOURCE:')
needle = 'let digest = contract::faces::face_digest(&plan, idx, &face);'
assert cases.count(needle)==1
cases = cases.replace(needle, 'crate::record(&plan,idx,&face);\n                '+needle)
Path('inputs.rs').write_text(cases+'\npub fn run(){'+''.join(n+'();' for n in names)+'}\n')
original = (src/'src/faces.rs').read_text()
Path('original.rs').write_text(original.replace('fn canonical(', 'pub fn canonical('))
shutil.copyfile(here/'adapter/transport.rs','agent_transport.rs')
adapter = (here/'adapter/faces.rs').read_text()
Path('adapted.rs').write_text(adapter)
for entry, default in [('face_digest','String::new()'),('tool_signature','Value::Null'),('type_text','String::new()')]:
    pos = adapter.index('{',adapter.index('fn '+entry+'('))+1
    adapter = adapter[:pos]+'if crate::skip("'+entry+'"){return '+default+';}'+adapter[pos:]
Path('fault.rs').write_text(adapter)

project = (here/'adapter/project.rs').read_text()
Path('project.rs').write_text(project)
stubs = {'project_webmcp':'Vec::new()', 'project_android_appfunctions':'Vec::new()',
         'project_apple_intents':'Vec::new()', 'public_web_manifest':'m.clone()',
         'mcp_progressive_tools':'Vec::new()', 'project_mcp_progressive':'Value::Null',
         'json_result':'Value::Array(Vec::new())', 'compute_manifest_digest':'String::new()'}
for entry, default in stubs.items():
    pos = project.index('{',project.index('fn '+entry+'('))+1
    project = project[:pos]+'if crate::skip("'+entry+'"){return '+default+';}'+project[pos:]
assert project.count('let size = cli_k::cli_web_manifest(')==1
project=project.replace('let size = cli_k::cli_web_manifest(',
                        'if crate::skip("skip_web_call"){return m.clone();}let size = cli_k::cli_web_manifest(')
assert project.count('seal_manifest(unpack(')==1
project=project.replace('seal_manifest(unpack(',
                        'if crate::skip("replace_web_result"){return m.clone();}seal_manifest(unpack(')
Path('project_fault.rs').write_text(project)
Path('project_entries.txt').write_text('\n'.join(stubs)+'\nskip_web_call\nreplace_web_result\n')

# Compare every call in the unmodified tests, including the tampered face.
inputs=Path('inputs.rs').read_text()
assert '    agent_manifest, mcp_progressive_tools,' in inputs
inputs=inputs.replace('    agent_manifest, mcp_progressive_tools,','    mcp_progressive_tools,')
Path('manifest_inputs.rs').write_text(inputs+'\nuse crate::inspect as agent_manifest;\n')
build = (here/'adapter/build.rs').read_text()
pos = build.index('{',build.index('fn agent_manifest('))+1
fault = 'let probe=std::env::args().nth(1);if probe.as_deref()==Some("agent_manifest"){return Err(String::new());}'
fault += """
    if crate::witness::fault("bypass") &&
        !matches!(probe.as_deref(), Some("agent_manifest"|"skip_commit"|"replace_commit"|"replace_tool")) {
        return contract::agent_manifest::agent_manifest(p);
    }
"""
# Faults at the actual transaction boundary, never installed in Cargo.
assert build.count('let size = cli_k::cli_append_tool(')==1
build=build.replace('let size = cli_k::cli_append_tool(', """
            let start=used[0] as usize;
            if probe.as_deref()==Some("skip_commit") {return Err(String::new());}
            let size = cli_k::cli_append_tool(""")
build=build.replace('if size != -1 {', """
            let size=if probe.as_deref()==Some("replace_commit") { -2 } else { size };
            if size>=0 && probe.as_deref()==Some("replace_tool") {
                // Overwrite K's first boolean after the four scalar strings.
                let at=start+5*6;
                assert!(rows[at]==1 || rows[at]==2);
                rows[at]=3-rows[at];
            }
            if size != -1 {""")
Path('build_adapter.rs').write_text(build[:pos]+fault+build[pos:])
shutil.copyfile(here/'adapter/link.rs','link.rs')

# These inherent methods cannot be added to the upstream crate's types
# in the driver. Copy the exact method body into a free function probe.
methods = (here/'adapter/json.rs').read_text()
names = re.findall(r'impl (\w+) \{', methods)
assert names == ['AgentManifest','RouteEntry','ShapeEntry','ToolAnnotations','ToolEntry']
with Path('project_fault.rs').open('a') as out, Path('project_entries.txt').open('a') as entries:
    for typ,body in re.findall(r'impl (\w+) \{.*?pub fn to_json\(&self\) -> Value \{(.*?)\n    \}', methods, re.S):
        name='json_'+typ
        print(name,file=entries)
        body=re.sub(r'\bself\b','value',body)
        print(f'#[allow(non_snake_case)] pub fn {name}(value:&{typ})->Value {{ if crate::skip("{name}"){{return Value::Null;}}{body}}}',file=out)
