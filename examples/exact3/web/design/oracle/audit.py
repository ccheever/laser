import os
from stage import root,work
from mutate import sample
if __name__=='__main__':
    import sys
    os.environ['CARGO_TARGET_DIR']=str(work/'mutant')
    sample([root/p for p in sys.argv[1:]])
