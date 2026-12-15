"""Preserve the stock doctest source and public signatures in the K overlay."""
from pathlib import Path
here=Path(__file__).resolve().parent

def install(src):
    file=src/'lamps/illuminance.rs'
    stock=file.read_text()
    adapter=(here/'illuminance.rs').read_text()
    for typ in ('Lamp','Spot'):
        docs=stock.split('impl '+typ+' {\n')[1].split('    pub fn illuminance')[0]
        adapter=adapter.replace('    // '+typ.upper()+'_DOC\n',docs)
    file.write_text(adapter)
    return ['lamps/illuminance.rs']
