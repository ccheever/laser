"""Size the residual host surface inside named source regions of the original files."""
from difflib import SequenceMatcher
from pathlib import Path
import os,sys
tree=Path(os.environ['RUST_TREE'])
overlay=Path(sys.argv[1])/'overlay'
regions={
    'hud': [(81,320),(459,842)],
    'late': [(10,157)],
    'layers': [(53,572),(608,673)],
    'lib': [(204,747)],
    'particle_report': [(7,128)],
    'particles': [(41,186),(199,672)],
    'pictures': [(33,255),(317,419)],
    'sync': [(11,99),(124,167),(185,460)],
    'text': [(19,49),(400,439),(591,768)],
    'picture_wait_wasm': [(11,86)],
}
for name,spans in regions.items():
    path=Path('game/2d','examples' if name=='picture_wait_wasm' else 'src',name+'.rs')
    ref=(tree/path).read_text().splitlines()
    actual=(overlay/path).read_text().splitlines()
    matched={start+i+1 for start,_,size in SequenceMatcher(None,ref,actual,autojunk=False).get_matching_blocks()
             for i in range(size)}
    retained=sum(any(a<=n<=b for a,b in spans) and ref[n-1].strip()!=''
                 and not ref[n-1].lstrip().startswith('//') for n in matched)
    print(name,','.join(f'{a}–{b}' for a,b in spans),f'{retained}/{len(ref)}',f'{retained/len(ref):.1%}')
