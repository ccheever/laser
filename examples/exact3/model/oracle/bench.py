import os
import re
import subprocess
print('mutation schedule, 2000 complete replays with exact output comparison')
print('pair,order,rust_ns,k_ns,rust_peak_rss_bytes,k_peak_rss_bytes')
for i in range(5):
    order=['rust','k'][::1 if i%2==0 else -1]
    ns,rss={},{}
    for arm in order:
        run=subprocess.run([os.environ.get('TIME_BIN','time'),'-l',os.environ['S']+'/bench',arm],capture_output=True,check=True,text=True)
        ns[arm]=int(run.stdout.strip())
        rss[arm]=int(re.search(r'(\d+)\s+maximum resident set size',run.stderr)[1])
    print(i+1,'-'.join(order),ns['rust'],ns['k'],rss['rust'],rss['k'],sep=',')
