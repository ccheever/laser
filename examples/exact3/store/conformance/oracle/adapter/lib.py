lib = (root/'rust/store/conformance/src/lib.rs').read_text()
def replace(start,end,text):
    global lib
    i=lib.index(start)
    j=lib.index(end,i+len(start))
    lib=lib[:i]+text+lib[j:]

lib=lib.replace('use exact_store_memory::Directories;', '#[cfg(test)] use exact_store_memory::Directories;\nmod reference;')
replace('        write!(', '\n    }', '''        let mut bytes=vec![0;64+self.operation.len()+self.detail.len()];
        let n=sc_k::sc_display(self.seed,self.step as u64,self.operation.as_bytes(),self.detail.as_bytes(),&mut bytes).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())''')
replace('fn drive_with_batch(', 'const ALL:',(adapter/'drive.rs').read_text()+'\n')
lib=lib.replace('    let batch = |a, b|', '''    let mut p=[0;7];
    assert!(sc_k::sc_interleave(&mut p).unwrap());
    let batch = |a, b|''')
lib=lib.replace('Operation::Put(vec![1], vec![a])','Operation::Put(vec![p[0]], vec![a])')
lib=lib.replace('Operation::Put(vec![2], vec![b])','Operation::Put(vec![p[1]], vec![b])')
lib=lib.replace('batch(11, 12)','batch(p[3], p[4])').replace('batch(41, 42)','batch(p[5], p[6])')
lib=lib.replace('[&[1], &[2], &[1]]','[&p[0..1], &p[1..2], &p[2..3]]')
for i,n in enumerate([11,12,41,42]):
    lib=lib.replace(f'Some(vec![{n}])',f'Some(vec![p[{3+i}]])')
lib=lib.replace('rows.len() < visit_limit','sc_k::sc_more(true,rows.len() as u64,visit_limit as u64).unwrap()')
lib=lib.replace('read.is_ok() && answers.len() + 1 < limit','sc_k::sc_more(read.is_ok(),answers.len() as u64+1,limit as u64).unwrap()')
lib=lib.replace('found == before || sees_latest','sc_k::sc_view(before!=after,found==before,sees_latest).unwrap()!=0')
lib=lib.replace('space.reclaimable <= space.disk','sc_k::sc_space(space.disk,space.reclaimable).unwrap()')
replace('        const SLICES:', '    fn space(', '''        let mut before=self.accept("space before maintenance",store.space())?.reclaimable;
        for slices in 1.. {
            let owed=self.accept("maintain",store.maintain())?;
            let after=self.accept("space after maintenance",store.space())?.reclaimable;
            match sc_k::sc_maintain(before,after,owed,slices).unwrap() {
                0=>return Ok(()),
                1=>before=after,
                2=>return self.equal("maintenance reclaimable",true,false),
                _=>return Err(self.difference("maintenance settles",format!("work still owed after {slices} slices"))),
            }
        }
        unreachable!()
    }

''')
replace('            format!("expected {}, found {}"', '\n        ))', '''            {
                let mut dst=vec![0;1060];
                let n=sc_k::sc_difference(format!("{expected:?}").as_bytes(),format!("{found:?}").as_bytes(),&mut dst).unwrap();
                dst.truncate(n as usize);
                String::from_utf8(dst).unwrap()
            },''')
replace('fn preview(', '#[cfg(test)]\nmod tests;', '')
(src/'lib.rs').write_text(lib)
shutil.copy(adapter/'reference.rs',src/'reference.rs')
