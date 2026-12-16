import suite,os,sys
from adapter.install import install
suite.prepare()
os.environ['FS_BUILD']=str(suite.work)
install(suite.work,suite.tree,suite.cli)
suite.suite('adapted',False)
if 'full' in sys.argv: suite.suite('adapted_full',True)
