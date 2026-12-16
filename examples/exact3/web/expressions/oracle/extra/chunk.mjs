export function check({k,call,assert}) {
    if(!k.laser_web_expressions_piece)return
    // A match split at every possible offset must be left for the next call.
    for(const [flags,key] of [[3,"value=resource.decode(parsed)"],[7,"row.decode(parsed)"]]){
        const anchor=Buffer.from(key)
        for(let i=0;i<anchor.length;i++){
            const head=Buffer.alloc(32,97)
            const src=Buffer.concat([head,anchor.subarray(0,i)])
            const used=src.length-anchor.length+1
            const args=[0,flags,0,0,0,src,Buffer.alloc(8)]
            assert.deepEqual(call("expressions_piece",args,used,src.subarray(0,used)),[used,0])
            call("expressions_piece",args,used-1,-1)
        }
    }
}
