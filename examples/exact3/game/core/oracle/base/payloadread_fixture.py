"""Use the caller-owned Custom definition and decoder from Delivery."""
from pathlib import Path
import os

src = (Path(os.environ['GC_ROOT'])/'delivery/oracle/adapter/probe.rs').read_text()
begin = src.index('#[derive(Debug, PartialEq)]\nstruct Custom')
Path('payloadread_game.rs').write_text(src[begin:src.index('fn fields()', begin)])
