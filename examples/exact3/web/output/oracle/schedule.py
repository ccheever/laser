from pathlib import Path
import shutil

def prepare(work,rust):
    original=(rust/'output_measure.rs').read_text()
    code='fn order(blobs:Vec<(String,&[u8])>,available:usize)->(Vec<(String,&[u8])>,usize,usize){\n'
    code+=original[original.index('    let total_bytes:'):original.index('    if blobs.len() == 1')]
    code+=original[original.index('    let mut work = blobs;'):original.index('    let threads =')]
    code+='    let threads = available\n'
    code+=original[original.index('        .min(8)'):original.index('    if threads <= 1')]
    code+='    (work,total_bytes,threads)\n}\n'
    publication=(rust/'output.rs').read_text()
    code+='fn collect_names(files:BTreeMap<String,usize>,assets:&mut BTreeMap<usize,Asset>)->String {\n'
    code+=publication[publication.index('    let mut assets: BTreeMap'):publication.index('    let mut keys = BTreeMap::new();',publication.index('pub(crate) fn publish_recorded'))]
    code+='''    names.iter().map(|n|{
        let f=files.get(n).copied().unwrap_or(0);
        let a=assets.get(n).map_or(0,|x|x.handle);
        format!("{f},{a},{}",(f!=0) as u8+2*(a!=0) as u8)
    }).collect::<Vec<_>>().join(",")
}
'''
    # Take the actual JSON construction and summary from publish_recorded.
    code+='use exact_op::Outcome;\nuse serde_json::json;\nfn outcomes(){\n'
    code+='''
    for count in [0,1,2,3] {
        let names=&["a","b","c"][..count];
        for raw_only in [true,false] {
            let mut measured=Vec::new();
            let artifacts=Vec::new();
            let compressed=vec![0;if raw_only{0}else{count}];
            let compression_bytes=if raw_only{0}else{count*7};
            for (i,name) in names.iter().enumerate(){
                let raw=i+7;
                let brotli=(!raw_only).then_some(i+2);
'''
    code+=publication[publication.index('        let entry = match brotli'):publication.index('    let mut receipt = receipt.map')]
    code+=publication[publication.index('    let mut outcome = Outcome::new'):publication.index('    Ok(outcome)')]
    code+='''
            let hex=|s:&str|s.bytes().map(|x|format!("{x:02x}")).collect::<String>();
            println!("result {count} {} {}",raw_only as u32,hex(&outcome.result.to_string()));
            println!("summary {count} {}",hex(&outcome.text));
        }
    }
}
'''
    code=code.replace('    #[cfg(test)]\n    {\n        outcome.result','    {\n        outcome.result')
    (work/'order.rs').write_text(code)
    shutil.copy('oracle/schedule.rs',work/'main.rs')

def replay(i,args,expected):
    names,sizes,available,total,workers=args
    n=len(names)
    code=f'''pub fn test_web_output_{i}() -> bool:
	var ends: FixedArray[u32,{n}]=fixed_new()
	var sizes: FixedArray[u64,{n}]=fixed_new()
	var jobs: FixedArray[u32,{n}]=fixed_new()
	var totals: FixedArray[u64,2]=fixed_new()
	for i in 0..<{n}: ends[i]=i+1
'''
    for index,size in enumerate(sizes.split(',')):
        code+=f'\tsizes[{index}]={int(size)}\n'
    code+=f'''	let n=web_measure_brotli_parallel(revisions: b"{names}", ends: ends.as_slice(), sizes: sizes.as_slice(), policy: 0, available: {available}, edit jobs: jobs.as_mut_slice(), edit totals: totals.as_mut_slice())
	if n!={n} or totals[0]!={total} or totals[1]!={workers}: return false
'''
    for index,job in enumerate(expected.split(',')):
        code+=f'\tif jobs[{index}]!={int(job)}: return false\n'
    return code+'\treturn true\n'

def inventory(i,args,expected):
    names,count=args
    n=len(names)
    values=expected.split(',')
    code=f'''pub fn test_web_output_{i}() -> bool:
	var ends: FixedArray[u32,{n}]=fixed_new()
	var flags: FixedArray[u8,{n}]=fixed_new()
	var rows: FixedArray[u32,{2*n}]=fixed_new()
	for i in 0..<{n}: ends[i]=i+1
	let n=web_output_inventory(names: b"{names}", ends: ends.as_slice(), files: {count}, edit rows: rows.as_mut_slice(), edit flags: flags.as_mut_slice())
	if n!={len(values)//3}: return false
'''
    for k in range(len(values)//3):
        f,a,tag=values[k*3:k*3+3]
        code+=f'\tif rows[{2*k}]!={f} or rows[{2*k+1}]!={a} or flags[{k}]!={tag}: return false\n'
    return code+'\treturn true\n'
