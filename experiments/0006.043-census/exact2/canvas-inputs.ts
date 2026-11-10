import {Recorder} from '../canvas/recorder.js';
import {fixtures} from '../apps/canvas-gallery/fixtures.ts';
import {writeFileSync} from 'node:fs';
const names=['arc','caps','dash','arcto','roundrect','linear','radial','alpha','composite','clip','clear'];
for(const name of names) {
 if(!fixtures[name]) throw new Error(name);
 const rec=new Recorder();
 fixtures[name](rec as any, {width:150,height:100,scale:2,time:0,elapsed:0} as any, []);
 const lists=rec._.take();
 if(lists.length!==1) throw new Error(name+': '+lists.length);
 writeFileSync(`census-canvas/${name}.bin`,lists[0]);
 console.log(name, lists[0].byteLength);
}
