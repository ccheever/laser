// A short state and a truncated word must never be confused with a match.
export function fields(call,assert) {
    const part=(text,auto,sensitive,last,state=Buffer.alloc(22))=>
        call('derives_field_part',[Buffer.from(text),auto,sensitive,last],state.length,'i64',state)
    for(const [pieces,auto,sensitive,want] of [
        [['pass','wORd'],0,0,1],[['pass','wORd '],0,0,0],
        [['transaction-','currency'],1,1,1],[['transaction-','currency'],1,0,0],
        [['transaction-','currencyX'],1,1,0],[['o','ff '],1,1,1],[['o','ff '],1,0,0],
        [['password',' ','one-time','-code'],1,0,1],[['c','C-','ü'.repeat(60)],1,0,1],
        [['x'.repeat(90),'cc-'],1,1,0],[['x'.repeat(30),'\fCC-'],1,1,1],
        [['x\v','off'],1,1,0],[['ü','\t','current-password'],1,0,1],
        [['x','new-password'],1,1,0],[['',''],1,0,0],
    ]){
        let state=Buffer.alloc(22)
        for(let i=0;i<pieces.length;i++){
            const last=+(i===pieces.length-1)
            const r=part(pieces[i],auto,sensitive,last,state)
            assert.equal(r.n,last?want:0,pieces.join('|'))
            state=Buffer.from(r.data)
        }
    }
    for(const [a,s,l] of [[2,0,0],[0,2,0],[0,0,2]])assert.equal(part('',a,s,l).n,-3)
    assert.equal(part([255],1,1,1).n,-2)
    assert.equal(part('',1,1,1,Buffer.alloc(21)).n,-1)
    assert.equal(part('',1,1,1,Buffer.alloc(22,22)).n,-3)
    assert.equal(part(' ',1,1,1,Buffer.alloc(22,21)).n,0)
}

export function orders(call,assert) {
    const u=xs=>Uint32Array.from(xs)
    for(const size of [31,32,33,34,63,64,65,128,129,513]){
        for(const keys of [size,13,1]){
            const names=Array.from({length:size},(_,i)=>String((size-i)%keys).padStart(4,'0'))
            const order=[...new Set(names)].sort().map(name=>names.indexOf(name))
            const text=Buffer.from(names.join(''))
            const spans=names.flatMap((_,i)=>[i*4,4])
            const run=(bytes,rows,cap)=>call('derives_inputs',[bytes,u(rows)],4*cap,'words',Buffer.alloc(4*cap,255))
            const r=run(text,spans,keys)
            assert.equal(r.n,keys)
            assert.deepEqual(r.data,Buffer.from(u(order).buffer))
            assert.equal(run(text,spans,keys-1).n,-1)
            for(const end of [[text.length+1,0],[text.length,1]]){
                assert.equal(run(text,spans.concat(end),keys).n,-3)
                assert.equal(run(text,spans.concat(end),keys-1).n,-1)
            }
            text[text.length-1]=255
            assert.equal(run(text,spans,size).n,-2)
        }
    }
}
