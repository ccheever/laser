"""Put original private Rust parsers next to their K comparisons in scratch."""
from pathlib import Path
import shutil

def prepare(game):
    web=game/'web'
    def section(path, start, end):
        text=path.read_text()
        i=text.index(start)
        return text[i:text.index(end,i)]
    reload=web/'src/reload.rs'
    adapter=Path('oracle/adapter')
    pieces=[
        section(reload,'fn escape_json','type OriginFactory'),
        section(reload,'fn parse_adopt_payload','fn adopt_staged_inner'),
        section(web/'src/schema.rs',"fn check<'a>",'fn check_payload'),
        'fn actions(text:&str) -> Vec<(Player,String)> {',
        section(reload,'let mut kept','let done = self.session.reconcile_actions'),
        'kept }',
        'fn seed(bytes:&[u8]) -> Result<(Vec<u8>,u64),Refusal> {',
        section(web/'src/lib.rs','let at = bytes.len().checked_sub(8);','Ok(Origin::of'),
        'Ok((args,seed)) }',
        'mod linked { use super::*;',
        section(adapter/'page.rs','fn written','struct Reflection').replace('exact_game_web::wide','crate::wide'),
        "pub fn check<'a>"+(adapter/'schema.rs').read_text().split("fn check<'a>",1)[1].replace('fn reason(', 'pub fn reason('),
        section(adapter/'devices.rs','pub fn rows(','#[macro_export]'),
        '}',
        section(web/'src/panic.rs','const CAPACITY','static TAKEN:'),
    ]
    from overlay import gpu_types
    gpu_types(web/'examples')
    shutil.copyfile(adapter/'wide.rs',web/'examples/web_wide.in')
    shutil.copyfile(adapter/'holding.rs',web/'examples/web_holding.in')
    shutil.copyfile(adapter/'frame.rs',web/'examples/web_frame.in')
    shutil.copyfile(adapter/'event.rs',web/'examples/web_event.in')
    dest=web/'examples/generated.rs'
    dest.write_text(Path('oracle/generated.rs').read_text()+'\n'+'\n'.join(pieces))
    shutil.copyfile(adapter/'build.rs',web/'build.rs')
