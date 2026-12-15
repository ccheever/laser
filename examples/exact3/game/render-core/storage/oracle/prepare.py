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
    original=original.replace('pages: KeyMap<u32, ', 'pages: Index<').replace('held: KeyMap<u32, ', 'held: Index<')
    original=original.replace('slots: OrderedMap<(Scope, Owner), (u32, u32)>','slots: Owners')
    original=original.replace('{KeyMap, KeySet, OrderedMap, PackKey}', 'PackKey')
    original+=(adapter/'index.rs').read_text()+(adapter/'owners.rs').read_text()
    original=(original[:original.index('impl Generations {')]+
              (adapter/'generations.rs').read_text().rstrip()[:-1]+original[original.index('    fn len(&self) -> u32 {'):])
    original=(original[:original.index('impl Instances {')]+(adapter/'instances.rs').read_text()+
              original[original.index('/// Entity generations can be read'):])
    original=original.replace('self.instances.data.fresh.contains(slot) {\n            return Pose::IDENTITY;',
                              'self.instances.data.fresh.contains(slot) {\n            return self.instances.data.resolve(slot,false,false,true);')
    original=(original[:original.index('#[inline(always)]\nfn encode_words')]+
              (adapter/'endpoints.rs').read_text()+original[original.index('/// One range of slots'):])
    original=original.replace('pose.admitted()', 'admitted(pose)').replace('{Lerp, Pose','{Pose')
    original=original.replace('pub(crate) fn mix(before: Pose, now: Pose, phase: f32) -> Pose {\n    before.lerp(now, phase)\n}', '')
    original=original.replace('/// A pose between two, as the shaders mix them: translation and scale along the\n/// line, rotation along the shorter arc.\n','')
    original=(original[:original.index('/// Single slots until')]+
              (adapter/'runs.rs').read_text()+original[original.index('/// One slot range, with its pending'):])
    return (original[:original.index('fn update_page(')]+
            original[original.index('/// Sparse slot membership'):original.index('    fn contains(')]+
            original[original.index('    #[inline]\n    fn count_op'):original.index('    fn update_run(')]+
            original[original.index('    fn drop_entities('):]+
            (adapter/'pages.rs').read_text())
