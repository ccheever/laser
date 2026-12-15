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

def poses_module(original):
    adapter=Path(__file__).resolve().parent/'adapter'
    original=(original[:original.index('/// Single slots until')].replace('KeyMap, KeySet, OrderedMap','KeyMap, OrderedMap')+
              (adapter/'runs.rs').read_text()+original[original.index('/// One slot range, with its pending'):])
    return (original[:original.index('fn update_page(')]+
            original[original.index('/// Sparse slot membership'):original.index('    fn contains(')]+
            original[original.index('    #[inline]\n    fn count_op'):original.index('    fn update_run(')]+
            original[original.index('    fn drop_entities('):]+
            (adapter/'pages.rs').read_text())
