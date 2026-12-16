"""Link the lead's two modules and type the ordered-view cursor explicitly."""
from work import *

def link_saved(body, folder=OUT):
    for name in ('pages.lsrk','bookmarks.lsrk'):
        shutil.copyfile(API/'shared'/name,folder/name)
    saved=(ROOT/'saved.lsrk').read_text()
    imports,code=saved.split('\n\n',1)
    view=(API/'oracle/storage/bookmarks.lsrk').read_text().replace('var cursor=', 'var cursor: LaOverlayCursor=')
    return '\n'.join((imports,body,code,view))
