"""Does each adapter propagate a changed K result, even after a real call?"""
from pathlib import Path
import re
import shutil
from group_runner import evidence, laser, oracle, run, rustc, work


def controls():
    directory = work/'marked'
    directory.mkdir(exist_ok=True)
    # Same shape and valid result types, distinguishable from the stock crate.
    edits = {
        'faces': [('b"string"', 'b"STRING"'), ('b"modifiers"', 'b"MODIFIERS"')],
        'manifest_value': [('b"name"', 'b"NAME"'), ('b"schema_version"', 'b"SCHEMA_VERSION"'),
                           ('b"read_only_hint"', 'b"READ_ONLY_HINT"')],
        'mcp': [('b"describe"', 'b"DESCRIBE"')],
        'projection': [('b"name"', 'b"NAME"')],
        'routes': [('rows[version+3]=1','rows[version+3]=2')],
        'web': [('return as_i64(used[0])', 'rows[9]=3\n\treturn as_i64(used[0])')],
    }
    for path in work.glob('*.lsrk'):
        code = path.read_text()
        for old,new in edits.get(path.stem, []):
            assert old in code
            code = code.replace(old,new)
        (directory/path.name).write_text(code)
    libs = []
    for name in ('faces','routes','web','mcp','agent_manifest'):
        run(2,'mark_'+name,[laser,'build',name+'.lsrk','--symbol-prefix','cli_agent_',
            '--release','--lean','--emit-abi','abi','--static-lib','lib'+name+'.a'],cwd=directory)
        libs += ['-l','static='+name]
    # Generate a separate escape to stock *after* the K call at each public
    # entry. A test succeeds only when the normal adapter returns the marker.
    adapter = oracle/'adapter'
    faces = (adapter/'faces.rs').read_text()
    project = (adapter/'project.rs').read_text() + (adapter/'build.rs').read_text()
    methods = (adapter/'json.rs').read_text()
    cases = {}
    for name in re.findall(r'^pub fn (\w+)\(',faces,re.M):
        cases[name] = ('faces_adapter', {'type_text':'&p, ty', 'tool_signature':'&p, 0',
                                        'face_digest':'&p, 0, &face'}[name])
    for name in re.findall(r'^pub fn (\w+)\(',project,re.M):
        cases[name] = ('adapter', {'agent_manifest':'&p','mcp_progressive_tools':''}.get(name,'&m'))
    fields = dict(AgentManifest='m',RouteEntry='m.routes[0]',ShapeEntry='m.shapes[0]',
                  ToolEntry='m.tools[0]',ToolAnnotations='m.tools[0].annotations')
    for typ,body in re.findall(r'impl (\w+) \{.*?pub fn to_json\(&self\) -> Value \{(.*?)\n    \}',methods,re.S):
        name = 'json_'+typ
        cases[name] = ('adapter','&'+fields[typ])
        project += f'pub fn {name}(value: &{typ}) -> Value {{'+re.sub(r'\bself\b','value',body)+'\n}\n'
    assert len(cases) == (faces+project).count('pub fn ') == (
        faces+(adapter/'project.rs').read_text()+(adapter/'build.rs').read_text()+methods).count('pub fn ')
    def instrument(source, namespace):
        def change(match):
            head,name,params,body = match.groups()
            args = ', '.join(arg.split(':')[0].strip() for arg in params.split(',') if arg.strip())
            stock = 'value.to_json()' if name.startswith('json_') else f'contract::{namespace}::{name}({args})'
            return (head+'\n    let answer = (|| {'+body+'\n    })();\n'
                    f'    if crate::substitute("{name}") {{ return {stock}; }}\n    answer\n}}')
        return re.sub(r'^(pub fn (\w+)\((.*?)\) -> [^\n]+?\{)(.*?)^}', change, source, flags=re.M|re.S)
    (work/'marked_faces.rs').write_text(instrument(faces,'faces'))
    (work/'marked_project.rs').write_text(instrument(project,'agent_manifest'))
    head = (oracle/'bench.rs').read_text().split('fn measure<')[0]
    head = head.replace('adapted.rs','marked_faces.rs').replace('project.rs','marked_project.rs')
    head = head.replace('    include!("build.rs");','')
    driver = [head, '''
fn substitute(entry: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(entry)
}
fn main() {
    let (mut p, face) = fixture();
    for i in 0..p.tools.len() {
        p.set_tool_face(i, "");
    }
    let ty = exact_plan::TypesId(p.types.iter().position(|r| r.kind == exact_plan::TypeKind::String).unwrap() as u32);
    let mut m = reference::agent_manifest(&p).unwrap();
    m.tools[0].doors = vec!["apple".into(), "android".into(), "web".into()];
''']
    for name,(module,args) in cases.items():
        stock = 'contract::faces' if module=='faces_adapter' else 'reference'
        answer = f'{stock}::{name}({args})'
        if name.startswith('json_'):
            answer = args[1:]+'.to_json()'
        driver.append(f'''    if {module}::{name}({args}) == {answer} {{
        println!("stock {name}");
        std::process::exit(7);
    }}''')
    (work/'propagate.rs').write_text('\n'.join(driver+['}']))
    rustc('propagate','propagate','-L','native=marked',*libs,deps=('serde_json','exact_plan'))
    run(2,'changed_results',['./propagate'])
    rejected=[]
    for name in cases:
        answer=run(2,'substitute_'+name,['./propagate',name],exits=(7,))
        assert answer.strip() == 'stock '+name
        rejected.append(name)
    evidence['returned_stock'] = dict(entries=list(cases),refused=len(rejected))
