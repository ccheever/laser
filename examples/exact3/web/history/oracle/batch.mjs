import {resolve} from 'node:path'
const g=await import(resolve('web/tests/routed-turn-differential/generate.mjs'))
const plans=await g.fixtures()
const fixtures=plans.map(p=>({...p,source:g.contract(p,'https://turn.example')}))
const root=process.env.EXACT_ROUTED_TURN_DIR
const journeys=[]
if(process.argv[2]==='journeys'){
  const home=await Bun.file(root+'/home-actions.json').json()
  for(const p of plans){
    if(p.discover_home)p.homeActions=home[p.id]
    for(const j of g.schedules(p,g.defaultSeeds.length)) journeys.push({...j,fixture:p.id})
  }
}
const {width,height,reply}=g
await Bun.write(root+'/batch.json',JSON.stringify({fixtures,width,height,reply,journeys}))
console.log(fixtures.length,journeys.length)
