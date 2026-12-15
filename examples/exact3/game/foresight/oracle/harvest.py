import os
from pathlib import Path
text=Path(os.environ['LANE_ROOT'],'rust/game/foresight/src/lib.rs').read_text().split('mod tests {')[1]
Path(os.environ['S'],'game.rs').write_text(text[text.index('use exact_game_core'):text.index('#[test]')])
