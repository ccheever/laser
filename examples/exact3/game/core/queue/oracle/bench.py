import csv
import subprocess
import sys
import statistics
writer=csv.writer(sys.stdout,lineterminator='\n')
writer.writerow(['round','order','rust_ns','k_ns','repeat_ns','rust_calls','k_calls','rust_bytes','k_bytes','checksum'])
samples=[]
for i in range(10):
    order=['rust','k','repeat'] if i%2==0 else ['k','rust','repeat']
    d={arm: list(map(int,subprocess.check_output(['./'+('rust' if arm=='repeat' else arm)],text=True).split())) for arm in order}
    a,b,c=d['rust'],d['k'],d['repeat']
    assert a[3]==b[3]==c[3] and a[1:]==c[1:]
    writer.writerow([i,'/'.join(order),a[0],b[0],c[0],a[1],b[1],a[2],b[2],a[3]])
    if i: samples.append([a[0],b[0],c[0],b[0]/a[0],c[0]/a[0]])
print('record-32 medians (Rust ns, K ns, repeat ns, K/Rust, repeat/Rust)',list(map(statistics.median,zip(*samples))),file=sys.stderr)

scale=csv.writer(open("scale.csv","w"),lineterminator='\n')
scale.writerow(["messages","round","stock_ns","integrated_ns","stock_bytes","integrated_bytes","checksum"])
for n in (5000,10000,20000,40000):
    pairs=[]
    for i in range(4):
        order=["rust","k"] if i%2==0 else ["k","rust"]
        results={arm:list(map(int,subprocess.check_output(["./"+arm,str(n)],text=True).split())) for arm in order}
        a,b=results["rust"],results["k"]
        assert a[3]==b[3]
        scale.writerow([n,i,a[0],b[0],a[2],b[2],a[3]])
        if i: pairs.append([a[0],b[0],b[0]/a[0]])
    print(n, "messages, median stock ns, integrated ns, paired ratio", list(map(statistics.median,zip(*pairs))),file=sys.stderr)
