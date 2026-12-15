from pathlib import Path
import os,subprocess,sys
from replay import join

Path('assertions.lsrk').write_text(join(Path.cwd()))
sys.exit(subprocess.call([sys.executable,'replay.py']))
