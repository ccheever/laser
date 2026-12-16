"""Record full suite output including the separately recovered tests."""
import gzip
from pathlib import Path

def logs(root,work,results,clean):
    for result in results:
        stage=result['stage']
        text=(work/(stage+'.log')).read_text()
        if result.get('crash'):
            text+='\n=== Unreported integration tests ===\n'
            text+=(work/(stage+'-recovered.log')).read_text()
        text=clean(text)
        path='oracle/'+stage+'.log.gz'
        result['log']=path
        (root/path).write_bytes(gzip.compress(text.encode(),mtime=0))
        assert str(work) not in text and str(Path.home())+'/' not in text
