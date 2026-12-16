"""One fresh process per measured arm. Keep instrumentation out of timing builds."""
import os
import re
import subprocess
import sys


def instrument(work):
    binding = work/'abi/storage.rs'
    text = binding.read_text()
    names = re.findall(r'^pub fn (rc_\w+)\(', text, re.M)
    assert len(names) == len(set(names)) and 'rc_sparse_apply' in names
    for i, name in enumerate(names):
        text, n = re.subn(r'(^pub fn '+name+r'\(.*?\{)$',
                          r'\1\n    super::CALLS['+str(i)+'].fetch_add(1, std::sync::atomic::Ordering::Relaxed);',
                          text, flags=re.M)
        assert n == 1
    text += f'\nstatic CALLS:[std::sync::atomic::AtomicU64;{len(names)}]=[const {{std::sync::atomic::AtomicU64::new(0)}};{len(names)}];\n'
    text += 'pub fn profile(){\n'
    for i, name in enumerate(names):
        text += f'let n=CALLS[{i}].load(std::sync::atomic::Ordering::Relaxed); if n>0{{println!("{name},{{}}",n);}}\n'
    binding.write_text(text+'}\n')
    arms = {
        'bench': 'measure(arm)',
        'order_bench': '[shipping::measure,batched::measure,section::measure,integrated::measure][arm]()',
        'pose_bench': '[stock::measure,compact::measure,pose_k::measure,pose_all::measure][arm](id)',
    }
    for program, expr in arms.items():
        p = work/(program+'.rs')
        code = p.read_text().split('fn main() {')[0]
        code += '''fn main() {
    let arm:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let id:u32=std::env::args().nth(2).unwrap().parse().unwrap();
    let digest=EXPR;
    println!("{}",digest);
    #[cfg(target_os="linux")]
    {
        let status=std::fs::read_to_string("/proc/self/status").unwrap();
        let hwm=status.lines().find(|line|line.starts_with("VmHWM:")).unwrap();
        let kb=hwm.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap();
        println!("{}",kb*1024);
    }
    rc_native::profile();
}
'''.replace('EXPR',expr)
        p.write_text(code)
    print('workload,arm,peak_rss_bytes,digest,function,calls')


def profile(work, program):
    workloads = {'bench':['mirror'], 'order_bench':['order'],
                 'pose_bench':['fragmented','settlement','owners']}
    for index, workload in enumerate(workloads[program]):
        expected = None
        for i, arm in enumerate(['shipping','matched','section','integrated']):
            output = work/(workload+'-'+arm+'.log')
            with output.open('w') as log:
                proc = subprocess.Popen([work/program,str(i),str(index)], cwd=work,stdout=log)
                _, status, resources = os.wait4(proc.pid,0)
                proc.returncode = os.waitstatus_to_exitcode(status)
                assert proc.returncode == 0, (workload,arm,status)
            checksum, *calls = output.read_text().splitlines()
            # wait4 can include the Python launcher before exec on Linux.
            if sys.platform.startswith("linux"):
                peak=int(calls.pop(0))
            else:
                peak=resources.ru_maxrss*(1 if sys.platform=="darwin" else 1024)
            if expected is None:
                expected = checksum
            assert checksum == expected and bool(calls) == (i>=2)
            for row in calls or ['-,0']:
                print(workload,arm,peak,checksum,row,sep=',')
