from shard import s,test
from pathlib import Path
src=(s/'device.lsrk').read_text()
data=(s/'sessions').read_bytes()
src+=test('sessions',data).replace('gd_replay','gd_sessions').replace('16384]','4096]')
(s/'recorder.lsrk').write_text(src)
