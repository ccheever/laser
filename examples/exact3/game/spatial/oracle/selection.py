"""Instrument a private copy after the stock nearest oracle has accepted every answer."""
from pathlib import Path
import shutil,sys
source,dest=map(Path,sys.argv[1:])
shutil.copytree(source,dest,dirs_exist_ok=True)
p=dest/'spatial/selection.rs'
s=p.read_text()
anchor='            let bound = 2 * (8 * requests.len() as u64 + work.cells);'
assert s.count(anchor)==1
p.write_text(s.replace(anchor,'''            let mut trace = Vec::new();
            for v in [work.cells,work.entries,work.exact] { trace.extend(v.to_le_bytes()); }
            for (q,found) in requests.iter().zip(&out) {
                for x in [q.point.x,q.point.y,q.point.z] { trace.extend(x.to_le_bytes()); }
                trace.extend((found.len() as u32).to_le_bytes());
                for near in found {
                    trace.extend(near.entity.index.to_le_bytes());
                    trace.extend(near.entity.generation.to_le_bytes());
                    trace.extend(near.distance.to_le_bytes());
                }
            }
            std::fs::write(format!("{n}-{per}-{}-{}",batch as u8,seeds.len()),trace).unwrap();
'''+anchor))
