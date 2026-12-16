"""Observe values at existing Rust call boundaries in a disposable workspace."""
from pathlib import Path
import re
import struct
from run import run,scratch

def harvest(engine):
    p=engine/"lines.rs"
    source=p.read_text()
    def insert(before,text):
        nonlocal source
        assert source.count(before)==1,before
        source=source.replace(before,text+"\n"+before)
    insert("            if bands.is_some() && line.height",'''            let mut predicted=self.start;
            let end=walk::advance_cell(&p.flow,&mut predicted,line.bytes.end);
            let mut publish=vec![0,self.start as u32,self.block.raw() as u32,self.probe_height.raw() as u32,
                p.flow.cells.len() as u32,end as u32,bands.is_some() as u32,line.height.raw() as u32,
                self.continuation as u32];''')
    insert("                self.probe_height = line.height;","")
    source=source.replace("                self.probe_height = line.height;",'''                self.probe_height = line.height;
                publish.extend([4,self.start as u32,self.block.raw() as u32,self.probe_height.raw() as u32,self.continuation as u32]);
                eprintln!("TE_OBS {publish:?}");''')
    insert("            self.continuation = true;",'''            publish.extend([5,self.start as u32,self.block.raw() as u32,self.probe_height.raw() as u32,1]);
            eprintln!("TE_OBS {publish:?}");''')
    insert("            self.x += p.prefix[i]",'''            let mut tab=vec![1,self.start as u32,self.settled as u32,self.next_tab as u32,i as u32,fit_end as u32];
            for v in [self.x,self.origin,p.prefix[i],p.prefix[self.settled],ew.0,ew.1,stop.interval,stop.minimum] {
                tab.extend([v.to_bits() as u32,(v.to_bits()>>32) as u32]);
            }''')
    source=source.replace("            self.next_tab += 1;",'''            self.next_tab += 1;
            tab.extend([self.x.to_bits()as u32,(self.x.to_bits()>>32)as u32,self.settled as u32,self.next_tab as u32]);
            eprintln!("TE_OBS {tab:?}");''')
    insert("            let fits = fits(used, render.width);",'''            let (phase,low,high) = match render.attempt {
                Attempt::Last=>(0,0,render.choices.len()),
                Attempt::Probe{low,high}=>(1,low,high),
                Attempt::Best(i)=>(2,i,i+1)
            };
            let mut trace=vec![2,phase,index as u32,low as u32,high as u32,render.earlier.len() as u32];
            for v in [used,render.width] { trace.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]); }''')
    insert("                    let finished = self.render.take().unwrap();\n                    if !finished.wrap_newline",'''                    trace.extend([4,0,0]);
                    eprintln!("TE_OBS {trace:?}");''')
    insert("        }\n    }\n}\n\nenum Attempt",'''            let (next,idx) = match render.attempt {
                Attempt::Last=>unreachable!(),
                Attempt::Probe{low,high}=>(1,low+(high-low)/2),
                Attempt::Best(i)=>(2,i),
            };
            trace.extend([if trace[5]!=render.earlier.len() as u32 {3} else if phase==1 && fits {2} else {1},next,idx as u32]);
            eprintln!("TE_OBS {trace:?}");''')
    insert("                inset.to_f64() + indent",'''                let mut band=vec![3,left.raw() as u32,right.raw() as u32,p.settings.width.raw() as u32,
                    (!p.tabs().is_empty())as u32,p.base_at(self.start)as u32,
                    p.settings.applies(PlaceRule::TabRange)as u32];
                for v in [indent,inset.to_f64()+indent,left.to_f64()+indent,right.to_f64()-left.to_f64()-indent] {
                    band.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);
                }
                eprintln!("TE_OBS {band:?}");''')
    p.write_text(source)
    rows=set()
    logdir=engine.parents[2]
    for args in [("--lib","lines::tests::"),("--test","place_rule"),("--test","css_text_and_shaping")]:
        log=run("cargo","test","--offline","--locked","-p","exact-text","--target-dir",scratch/"probe_target",
                *args,"--","--nocapture","--test-threads=1",cwd=logdir)
        cases=re.findall(r"test result: ok. (\d+) passed",log)
        data=re.findall(r"TE_OBS \[([\d, ]+)\]",log)
        assert data and int(cases[0])>0
        print(args,cases,len(data),"selection observations",flush=True)
        for raw in data:
            row=list(map(int,raw.split(",")))
            rows.add(struct.pack("<I"+"I"*len(row),len(row),*row))
    (scratch/"observed.bin").write_bytes(b"".join(sorted(rows)))
