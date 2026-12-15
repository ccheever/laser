const {strict:assert}=require('assert');
const w=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync(process.argv[2]))).exports;
const base=w.memory.grow(2)*65536,view=new DataView(w.memory.buffer);
let ptr=base;
const state=new BigUint64Array(w.memory.buffer,base+8192,58);
function slice(b) {
 let offset=ptr;ptr+=8;
 let address=state.byteOffset,len=state.length;
 if(typeof b=='string'){const bytes=new TextEncoder().encode(b);new Uint8Array(w.memory.buffer,ptr,bytes.length).set(bytes);len=bytes.length;address=ptr;ptr=(ptr+bytes.length+7)&~7}
 view.setUint32(offset,address,true);view.setUint32(offset+4,len,true);return offset;
}
let count=0;
function send(expect,x=0,y=0,z=0,u=0,a='',b=''){
 ptr=base;
 const status=w.laser_studio_call(slice(state),BigInt(x),BigInt(y),BigInt(z),BigInt(u),slice(a),slice(b),base+1024);
 assert.equal(status,0);assert.equal(view.getUint32(base+1024,true),expect,'at '+count+' '+state);count++;
}
let d="123456789abcdef0";
assert.equal(w.laser_studio_new(slice(state),2n,2n,slice(d),base+1024),0);
assert.equal(view.getUint8(base+1024),1);
send(12,1,3);send(11,1);send(12,0,0,0,0,'b','a');send(11,1);send(11,0,0,0,0,'c','a');send(12,0,0,0,0,'c','b');send(13,1);
send(13,1,0,0,0,d);send(13);send(10);
assert.equal(state[16],20n);send(10);send(10);send(0);
send(30,6,0);send(31);send(31);send(33);send(2);
assert.equal(state[4],2n);
send(14,2);send(14,0,0,0,0,'b','a');send(16,0,0,0,0,'b','b');send(19,1,0,0,0,d);
send(10);send(10);assert.equal(state[16],21n);send(10);send(0);
send(20,5);send(21,1);send(22,1);send(24,1);
const next='ffffffffffffffff';send(26,0,0,0,0,next);send(28,1,0,0,0,next);send(29);send(1);
send(30,6);send(41,2,1,BigInt('0x'+d),1,d);send(42);send(32);send(41,3,1,BigInt('0x'+d),0);send(42);send(32);send(31);send(31);send(2);
send(37,8);send(38);send(35,1,2,0xffffffffffffffffn,1,next);send(42);send(34);send(36,3,3,0xffffffffffffffffn);send(42);send(34);send(39);send(3);
assert.equal(state[4],0n);assert.equal(state[5],0n);
console.log(count,'steps');
