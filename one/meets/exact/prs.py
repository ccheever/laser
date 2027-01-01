"""The pull requests of a stretch of time, with their commits, as JSON lines: prs.py OUT FROM TO HOURS_A_QUESTION. Asks GitHub by `gh`."""
import json,subprocess,sys,datetime as dt,concurrent.futures as cf
OUT=sys.argv[1]; start=dt.datetime.fromisoformat(sys.argv[2]); end=dt.datetime.fromisoformat(sys.argv[3]); step=float(sys.argv[4])
Q='''query($q:String!,$c:String){search(type:ISSUE,query:$q,first:50,after:$c){issueCount pageInfo{hasNextPage endCursor} nodes{... on PullRequest{number title state createdAt mergedAt closedAt additions deletions changedFiles headRefOid headRefName baseRefName author{login} mergeCommit{oid} commits(first:60){totalCount nodes{commit{oid committedDate messageHeadline parents(first:2){totalCount}}}}}}}}'''
def win(w):
    a,b=w; q=f"repo:expo/exact is:pr created:{a.isoformat()}Z..{b.isoformat()}Z"; c=None; out=[]
    while True:
        cmd=['gh','api','graphql','-f','query='+Q,'-f','q='+q]+(['-f','c='+c] if c else [])
        for t in range(4):
            r=subprocess.run(cmd,capture_output=True,text=True)
            if r.returncode==0 and '"data"' in r.stdout: break
        else: print('FAIL',q,r.stderr[:200],file=sys.stderr); return out
        s=json.loads(r.stdout)['data']['search']
        out+=[n for n in s['nodes'] if n]
        if s['issueCount']>990: print('TOO MANY',q,s['issueCount'],file=sys.stderr)
        if not s['pageInfo']['hasNextPage']: return out
        c=s['pageInfo']['endCursor']
ws=[]; t=start
while t<end: n=min(t+dt.timedelta(hours=step),end); ws.append((t,n-dt.timedelta(seconds=1))); t=n
seen={}
with cf.ThreadPoolExecutor(8) as ex:
    for r in ex.map(win,ws):
        for p in r: seen[p['number']]=p
with open(OUT,'w') as f:
    for k in sorted(seen): f.write(json.dumps(seen[k])+'\n')
print(len(seen),'prs')
