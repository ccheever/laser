import os
from pathlib import Path
text=Path(os.environ['LANE_ROOT'],'rust/game/foresight/src/lib.rs').read_text().split('mod tests {')[1]
Path(os.environ['S'],'game.rs').write_text(text[text.index('use exact_game_core'):text.index('#[test]')])
root=Path(os.environ['LANE_ROOT'],'rust/game/foresight')
src=(root/'src/moment.rs').read_text()
Path(os.environ['S'],'crc.rs').write_text(src[src.index('fn crc32'):src.index('fn adler32')])
demo=(root/'tests/cairn_demo_reel.rs').read_text()
src=(root/'src/lib.rs').read_text()
sort=src[src.index('let mut sorted = recorded_inputs'):src.index('    let mut orig = ancestor.open()')]
gate=next(line.strip() for line in src.splitlines() if 'while idx < sorted.len() &&' in line)
Path(os.environ['S'],'schedule.rs').write_text(demo[demo.index('fn press_at'):demo.index('#[test]')]+'''
fn order(recorded_inputs:&[BranchInput])->(Vec<BranchInput>,Vec<u8>){
'''+sort+'''
    let mut idx=0;
    let mut counts=vec![];
    for step in 0..6 {
        '''+gate+''' idx+=1; }
        counts.push(idx as u8);
    }
    (sorted,counts)
}''')
