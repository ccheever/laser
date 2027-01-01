"""How fast do changes land? Reads prs.jsonl."""
import json,collections,datetime as dt,re,statistics as st
P=[json.loads(l) for l in open('prs.jsonl')]
T=lambda s: dt.datetime.fromisoformat(s.replace('Z','+00:00')) if s else None
print(collections.Counter(p['state'] for p in P))
m=[p for p in P if p['state']=='MERGED']
life=sorted((T(p['mergedAt'])-T(p['createdAt'])).total_seconds()/60 for p in m)
q=lambda a,x:a[min(len(a)-1,int(len(a)*x))]
print('open->merge minutes p10,p25,p50,p75,p90,p99',[round(q(life,x),1) for x in(.1,.25,.5,.75,.9,.99)])
print('commits per PR', [q(sorted(p['commits']['totalCount'] for p in m),x) for x in(.1,.25,.5,.75,.9,.99)])
def merges(p): return [c['commit'] for c in p['commits']['nodes'] if c['commit']['parents']['totalCount']==2]
mc=[len(merges(p)) for p in m]
print('PRs with >=1 merge commit in branch',sum(x>0 for x in mc),'of',len(m),'; total merges',sum(mc),'; max',max(mc))
print(collections.Counter(min(x,10) for x in mc))
g=sorted(T(p['mergedAt']) for p in m); d=sorted((b-a).total_seconds() for a,b in zip(g,g[1:]))
print('gap between landings s p10,p50,p90',[q(d,x) for x in(.1,.5,.9)])
print('files changed p50,p90,p99',[q(sorted(p['changedFiles'] for p in m),x) for x in(.5,.9,.99)], 'lines', [q(sorted(p['additions']+p['deletions'] for p in m),x) for x in(.5,.9,.99)])
cl=[p for p in P if p['state']=='CLOSED']; print('closed unmerged',len(cl))
