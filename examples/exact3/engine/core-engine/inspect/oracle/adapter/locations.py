"""Install the supplier's existing typed mirror in the scratch Contract dependency."""
from pathlib import Path as P
from workspace import write

def locations(rust,tree,lock):
    package=P('contract/cli')
    cargo=package/'Cargo.toml'
    dep='inspect-k={path="../../engine/core-engine/inspect-k"}'
    write(tree/cargo,(rust/cargo).read_text().replace('[dependencies]','[dependencies]\n'+dep,1))
    path=package/'src/map.rs'
    code=(rust/path).read_text()
    code=code.replace('entries: std::collections::BTreeMap<(u8, u64), DevelopmentLocation>,','entries: LocEntries,')
    a=code.index('impl DevelopmentTable {')
    code=code[:a]+code[code.index('\n}',a)+2:]
    a=code.index('    /// Validate before lookup')
    code=code[:a]+code[code.index('\n}',a):]
    mirror=P('oracle/adapter/table.rs').read_text()
    mirror=mirror.replace('cli_k::cli_development_table_node_locations','inspect_k::ce_inspect_node_count')
    write(tree/path,code+'\n'+mirror.replace('cli_k::','inspect_k::'))
    at=lock.index('dependencies = [',lock.index('name = "contract"'))+len('dependencies = [')
    return lock[:at]+'\n "inspect-k",'+lock[at:]
