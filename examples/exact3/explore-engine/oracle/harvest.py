from pathlib import Path

def prepare(rust,work,root):
    src=rust/'explore-engine/src'
    lib=(src/'lib.rs').read_text()
    # Reopen the modules unchanged under a harness root so a child can
    # observe FixtureOracle, which is private to check.rs.
    body=lib[lib.index('pub use check'):]
    modules=''.join(f'#[path="{src/name}.rs"] mod {name};\n' for name in ('prepared','host','fixture'))
    fixture=(src/'fixture.rs').read_text()
    controls=fixture[fixture.index("        let mut controls"):fixture.index("        let parsed = parse")]
    expr=fixture.split('let parsed = parse(&')[1].split(')\n')[0]
    host=(src/'host.rs').read_text()
    action=host[host.index('let id = match'):host.index('self.post(&id')]
    (work/'private.rs').write_text(modules+f'''
#[path="{root}/oracle/adapter/pack.rs"] mod pack;
mod check {{
    include!("{src}/check.rs");
    pub mod harvest {{ include!("{root}/oracle/harvest.rs"); }}
}}
fn control_text(app:Fixture)->(Vec<u8>,String){{
    let mut file=contract_syntax::parse(Prepared::source(app)).unwrap();
    let root=file.components.first_mut().unwrap();
    let names=root.actions.iter().flat_map(|a|a.name.bytes().chain([0])).collect();
    {controls}
    (names,{expr})
}}
fn action_name(action:u16,refuse:bool,second:bool)->String{{ {action} id }}
{body}
fn main() {{check::harvest::run()}}
''')
    # Reuse the pinned control and action builders verbatim on generated
    # inputs, without compiling a Contract for every generated identifier.
    (work/'builders.rs').write_text(f'''
use exact_model::fixtures::Fixture;
struct Root {{ actions: Vec<Action> }}
struct Action {{ name: String }}
fn controls(app: Fixture, names: &[&str]) -> String {{
    let root=Root {{actions:names.iter().map(|s| Action {{name:s.to_string()}}).collect()}};
    {controls}
    {expr}
}}
fn action(action:u16,refuse:bool,second:bool)->String{{ {action} id }}
''')
