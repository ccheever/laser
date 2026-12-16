// Each ABI loan must fit a u32. Split on frame boundaries and leave any
// incomplete final frame alone. The tests force short windows here too.
fn mix_windows(planar:&[f32], out:&mut [f32], channels:u32, stride:usize,
               silent:bool, swap:bool, limit:usize) {
    let ch=channels as usize;
    let frames=out.len()/ch;
    let width=frames*stride;
    let (left,right)=planar.split_at(width);
    let step=(limit/ch).min(limit/stride).max(1);
    for start in (0..frames).step_by(step) {
        let n=step.min(frames-start);
        let offset=start*stride;
        // A stride longer than one loan can only contribute one sample.
        let skip=stride.min(limit);
        let end=offset+n*skip;
        let dst=&mut out[start*ch..(start+n)*ch];
        assert!(crate::k::ns_planes(&left[offset..end],&right[offset..end],0,dst,
            channels,skip as u32,silent,swap).unwrap());
    }
}
