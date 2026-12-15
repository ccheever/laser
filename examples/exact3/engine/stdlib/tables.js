// Extract immutable Unicode 17 data offline. Context is evaluated in K.
if (process.versions.unicode !== "17.0") throw Error("need Unicode 17 data");
const map=[], classes=[];
let last=0;
function word(a,n) { for(let i=0;i<4;i++) a.push((n>>>(i*8))&255); }
for(let cp=0;cp<=0x10ffff;cp++){
  if(cp>=0xd800 && cp<=0xdfff)continue;
  const s=String.fromCodePoint(cp);
  const kind=/\p{Case_Ignorable}/u.test(s)?2:+/\p{Cased}/u.test(s);
  if(kind!==last){word(classes,cp);classes.push(kind);last=kind;}
  for(const [side,t] of [s.toLowerCase(),s.toUpperCase()].entries()) {
    if(s===t)continue;
    const bytes=Buffer.from(t);
    if(bytes.length>8)throw Error("wide mapping");
    word(map,cp*2+side);
    map.push(bytes.length,...bytes,...Array(8-bytes.length).fill(0));
  }
}
for(const [name,values] of Object.entries({map,classes})){
  const literal=values.map(v=>"\\x"+v.toString(16).padStart(2,"0")).join("");
  console.log('const STDLIB_'+name+': Slice[u8]=b"'+literal+'"');
}
