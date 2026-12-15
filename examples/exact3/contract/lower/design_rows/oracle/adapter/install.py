from pathlib import Path
import shutil
here=Path(__file__).parent
def install(lower):
    path=lower/'theme/inherit.rs'
    original=path.read_text()
    path.write_text((here/'inherit.rs').read_text()+'\n'+original[original.index('#[cfg(test)]\nmod tests'):])
