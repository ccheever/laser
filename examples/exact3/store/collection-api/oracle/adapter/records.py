"""Preserve only public type declarations. No Rust record codec remains."""
def replace_records(p,here):
    wire=p/'wire.rs'
    raw=wire.read_text()
    raw=raw[:raw.index('        impl Wire for $name')]+'    };\n}\n\n'+raw[raw.index('macro_rules! choice'):]
    wire.write_text(raw[:raw.index('        impl Wire for $name')]+'    };\n}\n\n'+raw[raw.index('pub(super) fn finish'):])
    records=p/'records.rs'
    raw=records.read_text()
    raw=raw[:raw.index('impl Wire for Value')]+raw[raw.index('choice! { Durability'):]
    raw=raw[:raw.index('impl Refusal {')]+raw[raw.index('choice! { EdgeState'):]
    records.write_text(raw[:raw.index('impl Wire for Row')]+(here/'records.rs').read_text())
    declarations=wire.read_text().split('pub(super) fn finish')[0]
    wire.write_text(declarations[declarations.index('pub trait Record'):]+(here/'wire.rs').read_text())
