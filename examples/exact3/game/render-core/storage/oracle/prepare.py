"""Keep Rust's element and observer declarations, replace order logic only."""
from pathlib import Path

def order_module(original):
    adapter=Path(__file__).resolve().parent/'adapter'
    entry=original[:original.index('impl PartialEq for Entry')].replace('use exact_game_core::data::KeySet;','')
    chunk=original[original.index('struct Chunk {'):original.index('/// The chunks of one order buffer:')]
    observer=original[original.index('pub(crate) trait Observer {'):original.index('/// Writes a chunk')]
    tests=original[original.index('#[cfg(test)]\n#[path ='): ]
    return (entry+chunk+observer+(adapter/'order.rs').read_text()+
            '\nimpl List {\n'+(adapter/'query.rs').read_text()+'}\n\n'+tests)
