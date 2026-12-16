"""The unit table load through the published steps of shared/unit_load.lsrk."""
from pathlib import Path


def adapter(dest):
    p = dest/'loop/src/units.rs'
    s = p.read_text()
    # Keep the stock listing for the contract and route toml_files through K.
    head = '\nfn toml_files(\n'
    assert s.count(head) == 1
    s = s.replace(head, '''
fn toml_files(
    root: &Path,
    directory: &str,
    visible: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    lo_load_toml_files(root, directory, visible)
}

fn lo_stock_toml_files(
''')
    start = s.index('        let id = file_unit(&file)\n')
    end = s.index('other than all"))?;\n', start)+len('other than all"))?;\n')
    assert s[start:end].count('\n') == 5
    s = s[:start]+'        let id = lo_load_unit_id(&file)?;\n'+s[end:]
    old = '.ok_or_else(|| format!("{file}: disappeared"))?'
    assert s.count(old) == 1
    s = s.replace(old, '.ok_or_else(|| lo_load_refusal(4, &file))?')
    p.write_text(s+'\n'+Path('oracle/load_adapter.rs').read_text())
