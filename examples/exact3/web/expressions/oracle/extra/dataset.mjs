export function check({k,call}) {
    if(!k.laser_web_dataset_emit)return
    // The one-byte kind is an ASCII digit in the inclusive range 0..4.
    for(const [kind,want] of [[47,-3],[48,Buffer.from('({"data-a":"b"})')],[52,-6],[53,-3]]) {
        const triple=Buffer.of(1,0,0,0,97,1,0,0,0,kind,1,0,0,0,98)
        call("dataset_emit",[0,triple,Buffer.alloc(8)],64,want)
    }
}
