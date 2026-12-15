from pathlib import Path
import re
for file in Path('modules').read_text().split():
    text=Path(file).read_text()
    if file.endswith('math/vector.lsrk'):
        for name in ['finite','v3_add','v3_scale','cross','q_rotate']:
            print(re.search(r'(?m)^(?:pub )?fn gm_'+name+r'\(.*(?:\n\t.*)*',text)[0])
    else:
        print(text)
