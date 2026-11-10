#!/usr/bin/env python3
"""Create only throwaway drivers in the pinned private clone. Run from its root."""
from pathlib import Path
p=Path('apps/caltrain/web/src/bin/metrics.rs')
s=p.read_text().replace('fn main() {', 'fn census_once() {', 1)
s+='\nfn main() {\n let start = Instant::now();\n let mut n = 0;\n while start.elapsed().as_secs_f64() < 25.0 { census_once(); n += 1; }\n eprintln!("census iterations={n} elapsed={:?}", start.elapsed());\n}\n'
p.with_name('census_metrics.rs').write_text(s)
p=Path('apps/markdown/parse/examples'); p.mkdir(exist_ok=True)
p.joinpath('census.rs').write_text('''use std::{time::Instant, hint::black_box};
fn main() {
 let path=std::env::args().nth(1).expect("document path");
 let text=std::fs::read_to_string(&path).unwrap();
 let start=Instant::now(); let mut n=0; let mut blocks=0;
 while start.elapsed().as_secs_f64()<25.0 {
  let doc=markdown_parse::parse(black_box(&text), &|s|s.to_owned());
  blocks=doc.blocks.len(); black_box(&doc); n+=1;
 }
 eprintln!("file={path} bytes={} blocks={blocks} iterations={n} elapsed={:?}",text.len(),start.elapsed());
}
''')
