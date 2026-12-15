import subprocess, statistics
def sample(mode):
    p = subprocess.run(['/usr/bin/time','-f','%M','./diff',mode], capture_output=True, text=True, check=True)
    _, n, digest, ns = p.stdout.split()
    assert n == "2000000"
    return digest, int(ns), int(p.stderr)
reference = sample("rust")[0]
assert sample("k")[0] == reference
ratios = []
noise = []
print("round,Rust ns,K ns,control ns,Rust KiB,K KiB,control KiB")
for i in range(11):
    results = [sample(m) for m in (["rust","k","rust"] if i%2 else ["k","rust","rust"])]
    if not i%2:
        results[0], results[1] = results[1], results[0]
    assert all(r[0] == reference for r in results)
    a,b,c = [r[1] for r in results]
    ratios.append((b/a-1)*100)
    noise.append((c/a-1)*100)
    print(i,a,b,c,*(r[2] for r in results),sep=",")
print(reference, statistics.median(ratios), sorted(ratios)[2:9:6], statistics.median(noise))
