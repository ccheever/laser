from pathlib import Path
import os, subprocess

def vectors(work,phase):
    site=work/'tree'
    p=site/'session/src/origin.rs'
    original=p.read_text()
    vector=work/(phase+'.tsv')
    os.environ['SES_VECTOR_PATH']=str(vector)
    cmd=['cargo','test','--offline','--locked','-p','exact-session','--lib','--','--exact','origin::ses_origin_oracle::vectors']
    try:
        p.write_text(original+'\n'+Path('oracle/adapter/private.rs').read_text())
        with (work/(phase+'_vectors.log')).open('w') as f:
            subprocess.run(cmd,cwd=site,stdout=f,stderr=subprocess.STDOUT,check=True)
        assert '1 passed' in (work/(phase+'_vectors.log')).read_text()
        return vector.read_text()
    finally:
        p.write_text(original)
