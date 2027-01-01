"""Adds up what inside.py found. Reads clash.*.json. With --examples it shows some."""
import json,glob,collections,random,sys
Z=[z for p in glob.glob('clash.[0-9].json') for z in json.load(open(p))]
print(len(Z),'clashes in',len(set((z[3]) for z in Z)),'files'); C=collections.Counter((z[0],z[1]) for z in Z); H=collections.Counter(z[0] for z in Z)
for h,n in H.most_common():
    print(f'\n{n:5} {100*n/len(Z):5.1f}% {h}'); [print(f'      {v:5} {100*v/len(Z):5.1f}% {w}') for (hh,w),v in C.most_common() if hh==h][:9]
random.seed(5)
for h in H if '--examples' in sys.argv else ():
    print('\n##',h)
    for z in random.sample([z for z in Z if z[0]==h],min(6,H[h])): print('  ',z[1],'|',z[3],'|',' / '.join(z[4])[:60],'\n       A',z[2][0][:130],'\n       B',z[2][1][:130])
