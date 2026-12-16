// Appended to wasm.js in the refusal pass. Exercise omitted options, invalid
// IDs, truncated rows and short loans at every position of a small output.
const u32 = (...values) => Buffer.from(new Uint32Array(values).buffer)
const absent = 0xffffffff
const refuse = (name, data) => assert.equal(invoke('symbol_'+name, data, 512),-2,name)
const short = (name, data) => {
    const answer = invoke('symbol_'+name, data, 512)
    assert.ok(Buffer.isBuffer(answer))
    for(let n=0; n<answer.length; ++n) assert.equal(invoke('symbol_'+name,data,n),-1,name)
}
const none=u32(1,1,0,0,0,0,0,absent,0,0)
const noComponent=invoke('symbol_elements',none,512)
assert.deepEqual(JSON.parse(noComponent.toString()),{attrs:[],col:0,end_col:0,file:"\u0001",line:0,tag:"\u0001"})
assert.equal(invoke('symbol_elements',u32(0,1),0).length,0)
refuse('elements',u32(2,0))
refuse('elements',u32(1,1,0,0,0,0,0,absent,0,1))
refuse('elements',u32(1,1,0,0,0,0,0,absent,0,1,2,0,0,0,0,0,absent,0,0,0,0))
refuse('elements',u32(1,1,absent,0,0,0,0,absent,0,0))
short('elements',none)
const packet=(rows,words)=>{
    const values=words.map(x=>Buffer.from(x))
    const bytes=[]
    const start=4*rows.length
    for(const s of values) bytes.push(u32(s.length),s)
    let pos=start
    const ids=values.map(s=>{const at=pos;pos+=4+s.length;return at})
    return Buffer.concat([u32(...rows.map(x=>typeof x==='string'?ids[Number(x)]:x)),...bytes])
}
const bad=[255]
for(const p of [u32(2,0),u32(1,1),u32(1,1,absent),packet([1,1,'0'],[bad])]) refuse('aliases',p)
short('aliases',packet([1,4,'0','1','2','3'],['1a','@','class','class_']))
for(const p of [u32(2,0,0),u32(1,1,0),packet([0,0,'0'],[bad])]) refuse('signature',p)
short('signature',packet([1,1,'0','1','2'],['number','label','string']))
for(const p of [u32(0,0,0,1,0,0,0),u32(0,0,0,0,1,0,0),u32(0,0,0,0,0,1,0),u32(0,0,0,0,0,0,1),
    u32(0,2,0,0,0,0,0),u32(0,0,2,0,0,0,0),u32(absent,0,0,0,0,0,0),
    packet(['0',0,0,1,0,0,0,'1',4],['abc','abd']),packet(['0',0,0,1,0,0,0,'1',1],['abc',bad])]) refuse('hint',p)
for(const i of [0,1,4,5,6]) {
    const row=['0','0',0,0,'0','0','0']
    row[i]='1'
    refuse('hides',packet(row,['x',bad]))
}
for(const p of [u32(0,0,1),u32(0,0,1,0,absent,0,1),u32(0,99,1,0,absent,0,0),
    u32(0,0,1,99,absent,0,0),u32(0,0,1,0,99,0,0)]) refuse('shadows',p)
refuse('declared',u32(0,0,0,0,1))
for(const p of [u32(1),u32(1,99,absent),u32(1,0,99)]) refuse('file_by_file',p)
for(const p of [u32(99,0,0,0,0,0),u32(absent,1,0,0,0,0),u32(absent,0,1,0,0,0),
    u32(absent,0,0,1,0,0),u32(absent,0,0,0,1,0),u32(absent,0,1,0,0,0,0,0,0,0,0,0),
    u32(absent,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1)]) assert.equal(invoke('symbols_json',p,512),-2)
assert.equal(invoke('editor_symbols_json',u32(absent,0,0,0,0,absent),512),-2)
assert.equal(w.laser_test_cli_symbol_private(start),0)
assert.equal(new DataView(w.memory.buffer).getUint8(start),1)
// A four-byte length word can also be borrowed from the header itself.
assert.equal(invoke('symbol_signature',u32(0,0,0),32).toString(),'() => ')
assert.equal(invoke('symbol_hint',u32(0,0,0,0,0,0,0),32).length,0)
for (const [kind, timer, shape, result] of [[2,0,'action',''],[2,0,'Action','fix'],[1,0,'action','fix'],[1,1,'other',''],[3,0,'x','']]) {
    const data=packet(['0',timer,0,1,0,0,1,'1',kind,'2'],['fox','fix',shape])
    assert.equal(invoke('symbol_hint',data,32).toString(),result)
}
assert.equal(invoke('symbols_json',u32(absent,0,0,0,0,0),64).toString(),'{"definitions":[],"references":[]}')
const single=u32(absent,1,0,0,0,0,8,8,absent,absent,absent,8,0,0,0,0,absent)
assert.equal(JSON.parse(invoke('symbols_json',single,512).toString()).definitions[0].name,'')
const choose=(name,rows,want)=>assert.equal(invoke('symbol_'+name,rows,512).toString(),want)
choose('file_by_file',packet([4,'0','1','2','3','0','1','4',absent],['file','contract','module','json','x']),'1001')
for(const [source,bits] of [[8,'11'],[9,'10']])
    choose('shadows',packet([source,'0',2,'1','2',0,1,9,'0',absent,2,0],['App','X','a#b#App']),bits)
choose('declared',u32(2,3,3,0,3,2,3,3,0,2,2,2,0,2,4,4,0),'0')
// A later malformed row cannot override an earlier refusal.
const first=u32(1,0,1,0,0,0,absent,0,0,0,0)
const wrong=u32(2,0,0,0,0,0,absent,0,0,0,0)
const attrs=Buffer.concat([u32(1,1,0,0,0,0,0,absent,0,2),first,wrong])
assert.equal(invoke('symbol_elements',attrs,12),-1)
assert.equal(invoke('symbol_elements',u32(1,2,0,0,0,0,0,absent,0,0),0),-1)
assert.equal(invoke('editor_symbols_json',Buffer.concat([u32(absent,0,0,10,0,24,40),none]),36),-1)
assert.equal(invoke('editor_symbols_json',u32(absent,0,0,1,100,40,absent,absent,8,8,8,1,0),60),-1)
