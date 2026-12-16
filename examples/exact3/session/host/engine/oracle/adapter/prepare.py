from pathlib import Path
import sys
src=Path(sys.argv[1])/"src"
parts=["tags","replies","journal","capture","carrier","effects","dispatch","style"]
(src/"lib.rs").write_text("\n".join(Path("oracle/adapter",p+".rs").read_text() for p in parts))
