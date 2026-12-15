"""Harvest complete sheet spans from unmodified fixture publications."""
import json
from pathlib import Path
def sheets(directory):
    rows=[]
    for style,tag in [('grouped',1),('inset-grouped',2),('plain',4)]:
        for cardless in [True,False]:
            rows.append((style+'-'+str(cardless).lower(),tag,int(not cardless),[],b''))
    rows.extend([('review-paint',2,5,[4,0,0,3],b'7px'),
                 ('symbols',2,9,[6,1,0,4],b'20px'),
                 ('conditional-live',2,9,[],b''),
                 ('edges-1',2,3,[],b'')])
    data=[]
    for name,tag,flags,words,text in rows:
        html=(directory/(name+'-false')/'index.html').read_text()
        start=html.index(':is([data-exact-list-style=')
        stop=html.index('html{color-scheme:',start)
        data.append([name,tag,flags,words,text.decode(),html[start:stop]])
    return json.dumps(data,indent=2)+'\n'

def replay(stage):
    result=''
    rows=json.loads(Path('oracle/sheets.json').read_text())
    stage['sheets']=len(rows)
    for name,tag,flags,words,text,css in rows:
        size=len(css.encode())
        result+=f'''pub fn test_web_sheet_{name.replace('-','_')}() -> bool:
	facets fuel
	var dst: FixedArray[u8, {size}]=fixed_new()
	var words: FixedArray[u32, 4]=fixed_new()
'''
        for i,w in enumerate(words):
            result+=f'\twords[{i}]={w}\n'
        result+=f'''	let n=web_grouped_emit(styles: {tag}, flags: {flags}, overrides: words.as_slice().take({len(words)}), values: b"{text}", edit dst: dst.as_mut_slice())
	return n=={size} and dst.as_slice().eq_at(0,b{json.dumps(css)})
'''
    return result
