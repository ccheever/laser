"""Observe the reference executor's visited command ranges in a disposable copy."""
from pathlib import Path
import shutil, re

def instrument(src):
    shutil.copy('oracle/adapter/tag.rs',src)
    with (src/'lib.rs').open('a') as stream: stream.write('\nmod tag;\n')
    file=src/'submit.rs'
    s=file.read_text()
    s=s.replace('        let mut i = 0;', '''        let tags:Vec<_>=frame.commands.iter().map(crate::tag::tag).collect();
        let mut trace=Vec::new();
        let mut i = 0;''')
    s=s.replace('                i += 1;\n                continue;', '''                trace.push((i,i+1,0));
                i+=1;
                continue;''')
    for marker,code in [('let scope = self.raw.push_error_scope(wgpu::ErrorFilter::Validation);\n                let end = i',1)]:
        assert s.count(marker)==2
    s=s.replace('            let start = i;','            let start = i;\n            let action;')
    s=s.replace('                i = end;', '                action=1; i=end;',1)
    s=s.replace('                i = end;', '                action=2; i=end;',1)
    s=s.replace('                self.command(frame, i);','                action=3; self.command(frame, i);')
    s=s.replace('                i = end - 1;', '                action=4; i=end-1;')
    s=s.replace('                picture = self.command', '                action=5; picture = self.command')
    s=s.replace('            i += 1;\n        }\n        if let Some(ts)', '''            i += 1;
            trace.push((start,i,action));
        }
        if !trace.is_empty(){
            let mut line=String::from("WGBATCH ");
            use std::fmt::Write;
            for tag in tags {write!(line,"{tag:02x}").unwrap();}
            for (start,end,op) in trace{write!(line," {start}:{end}:{op}").unwrap();}
            println!("{line}");
        }
        if let Some(ts)''')
    assert s.count('action=')==5 and 'WGBATCH ' in s
    file.write_text(s)

def batches(output):
    from collections import Counter
    found=Counter(re.findall(r'WGBATCH ([0-9a-f]+(?: \d+:\d+:\d+)+)',output))
    if not found: raise ValueError('No recorded ranges')
    results=set()
    for line in found:
        tags,*steps=line.split()
        raw=bytes.fromhex(tags)
        for step in steps:
            start,end,op=map(int,step.split(':'))
            # Supply the next tag too. Otherwise a writer that consumed
            # the rest of its input would pass a one-span test.
            part=raw[max(0,start-1):end+1]
            at=min(start,1)
            stop=end-start+at
            b=''.join('\\x%02x'%x for x in part)
            results.add(f'wg_batch(tags: b"{b}", start: {at})=={(stop<<32)|op}')
    return sorted(results),sum(found.values())
