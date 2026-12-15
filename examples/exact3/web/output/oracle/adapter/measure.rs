    schedule(blobs,Measure::ExactBrotli)
}
pub(crate) fn schedule(blobs:Vec<(String,&[u8])>, policy:Measure)->Result<(BTreeMap<String,usize>,usize),Box<Diagnostic>>{
    let (ids,ends)=crate::output::pack(blobs.iter().map(|x|x.0.as_str()));
    let sizes:Vec<_>=blobs.iter().map(|x|x.1.len() as u64).collect();
    let mut jobs=vec![0;blobs.len()];
    let mut totals=[0;2];
    let workers=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1);
    let n=web_output_k::web_measure_brotli_parallel(&ids,&ends,&sizes,policy as u32,workers.try_into().unwrap(),&mut jobs,&mut totals).unwrap();
    let work:Vec<_>=jobs[..usize::try_from(n).unwrap()].iter().map(|&i|blobs[i as usize].clone()).collect();
    let total_bytes=totals[0].try_into().unwrap();
    let threads=totals[1];
