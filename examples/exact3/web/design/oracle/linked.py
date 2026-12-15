from integrate import execute, dest, tree, targeted, routes
from adapter.install import install
from join_edits import edits

def link():
    edits()
    install(tree,dest)
    return execute('linked',True,extra=targeted)
if __name__=='__main__':
    link()
    execute('dependent',True,routes)
    execute('linked-web',True)
