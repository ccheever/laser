// Adapt the generated status and output pointer ABI to the example's exports.
export async function reading(bytes) {
    const {instance:{exports:w}}=await WebAssembly.instantiate(bytes);
    const result=w.memory.grow(1)*65536;
    function load(status) {
        if(status) throw Error('FX status '+status);
        return new DataView(w.memory.buffer).getBigUint64(result,true);
    }
    return {
        fx_digest:()=>load(w.laser_fx_digest(result)),
        fx_frame:count=>load(w.laser_fx_frame_report(count,result)),
    };
}
