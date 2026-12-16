"""Keep Rust's element and observer declarations, replace order logic only."""
from pathlib import Path

def key_loans(adapter):
    return 'mod key_loans {\n'+(adapter/'key_loans.rs').read_text()+'}\n'

def order_module(original):
    adapter=Path(__file__).resolve().parent/'adapter'
    entry=original[:original.index('impl PartialEq for Entry')].replace('use exact_game_core::data::KeySet;','')
    chunk=original[original.index('struct Chunk {'):original.index('/// The chunks of one order buffer:')]
    observer=original[original.index('pub(crate) trait Observer {'):original.index('/// Writes a chunk')]
    tests=original[original.index('#[cfg(test)]\n#[path ='): ]
    observer=observer.replace('    chunks: Vec<Chunk>,','    chunks: Vec<Chunk>,\n    loans: RowLoans,')
    return (entry+chunk+observer+key_loans(adapter)+(adapter/'rows.rs').read_text()+(adapter/'order.rs').read_text()+
            '\nimpl List {\n'+(adapter/'query.rs').read_text()+'}\n\n'+tests)

def poses_module(original):
    adapter=Path(__file__).resolve().parent/'adapter'
    original=original.replace('held: KeyMap<u32, (PoseRange, Users)>','held: Held')
    original=original.replace('slots: OrderedMap<(Scope, Owner), (u32, u32)>','slots: Owners')
    original=original.replace('{KeyMap, KeySet, OrderedMap, PackKey}', 'PackKey')
    original=original.replace('    taken: Vec<(Scope, Owner)>,\n','')
    original+=key_loans(adapter)+(adapter/'index.rs').read_text()+(adapter/'owners.rs').read_text()
    original=(original[:original.index('impl Generations {')]+
              (adapter/'generations.rs').read_text().rstrip()[:-1]+original[original.index('    #[cfg(debug_assertions)]\n    fn counters(&self)'):])
    original=(original[:original.index('impl Instances {')]+(adapter/'instances.rs').read_text()+
              original[original.index('/// Entity generations can be read'):])
    original=(original[:original.index('#[rustfmt::skip] impl PackKey for ScopeKey')]+
              (adapter/'routing.rs').read_text()+original[original.index('/// Set in the number of a slot'):])
    original=original[:original.index('impl Range {', original.index('impl Default for Range {'))]+original[original.index('/// Single slots until'):]
    facade=original.index('/// Entity generations can be read')
    original=(original[:original.index('    pub fn write(&mut self, slot:',facade)]+
              original[original.index('    pub fn finish(',facade):original.index('    fn generations(',facade)]+
              original[original.index('    pub fn slot(',facade):])
    original=(original[:original.index('#[inline(always)]\nfn encode_words')]+
              (adapter/'endpoints.rs').read_text()+original[original.index('/// One range of slots'):])
    original=original.replace('pose.admitted()', 'admitted(pose)').replace('{Lerp, Pose','{Pose')
    original=original.replace('pub(crate) fn mix(before: Pose, now: Pose, phase: f32) -> Pose {\n    before.lerp(now, phase)\n}', '')
    original=original.replace('/// A pose between two, as the shaders mix them: translation and scale along the\n/// line, rotation along the shorter arc.\n','')
    original=(original[:original.index('/// Single slots until')]+
              (adapter/'runs.rs').read_text()+original[original.index('/// One slot range, with its pending'):])
    return (original[:original.index('fn update_page(')]+
            original[original.index('impl Default for Range {'):]+
            (adapter/'pages.rs').read_text())
