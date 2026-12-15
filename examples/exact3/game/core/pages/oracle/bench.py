import subprocess

print("pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,rust_repeat_ns,k_repeat_ns")
for i in range(7):
    results = {}
    for arm in (['rust','k'] if i%2==0 else ['k','rust']):
        first, repeat, peak = map(int, subprocess.check_output(['./bench',arm]).split())
        results[arm] = first, peak, repeat
    print(i, *(results[arm][j] for j in range(3) for arm in ['rust','k']),sep=',')
