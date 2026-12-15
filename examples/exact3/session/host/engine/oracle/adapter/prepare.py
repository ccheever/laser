from pathlib import Path
import sys
src=Path(sys.argv[1])/"src"
parts=["tags","journal","capture","carrier","dispatch","style"]
(src/"lib.rs").write_text("\n".join(Path("oracle/adapter",p+".rs").read_text() for p in parts))
