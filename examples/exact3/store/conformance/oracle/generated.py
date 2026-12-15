# The same step encoder as the fixed stock vectors, plus the unmodified
# Rust preview and Difference display. The adapter's tapes are private.
stock=rust/'store/conformance/src'
lib=(stock/'lib.rs').read_text()
source=(here/'oracle/main.rs').read_text().split('fn main()')[0]
source=source.replace('include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generate.rs"));',(stock/'generate.rs').read_text())
source+=lib[lib.index('#[derive(Debug)]'):lib.index('pub fn drive(')]
source+=lib[lib.index('fn preview('):lib.rindex('#[cfg(test)]')]
source+=(here/'oracle/generated.rs').read_text()
example=src.parent/'examples/generated.rs'
example.parent.mkdir(exist_ok=True)
example.write_text(source)
try:
    output=run('cargo','run','--offline','--locked','--release','-p','exact-store-'+crate,'--example','generated',cwd=work)
    generated=json.loads(output)
    assert generated['cases_per_entry']>=1_000_000 and generated['entries']
    evidence['generated']=generated
finally:
    example.unlink()
