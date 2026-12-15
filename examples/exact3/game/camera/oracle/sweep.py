"""Print how many faults the audit seeds in a file: all of kmutate's
condition and arithmetic faults and up to 40 of its constants."""
import shutil, sys
from importlib.machinery import SourceFileLoader

def planned(path):
    km = SourceFileLoader('kmutate', shutil.which('kmutate')).load_module()
    faults = km.faults(open(path, encoding='utf-8').read())
    return sum(f[0] < 3 for f in faults) + min(40, sum(f[0] == 3 for f in faults))

if __name__ == '__main__':
    print(planned(sys.argv[1]))
