from pathlib import Path
import re


def join(*files):
    def normalize(code):
        code = re.sub(r'^from .*\n', '', code, flags=re.M)
        return re.sub(r'^(  )+', lambda m: '\t'*(len(m[0])//2), code, flags=re.M)
    return ''.join(normalize(Path(f+'.lsrk').read_text())+'\n' for f in files)


base = 'vendor/base/007/'
text='vendor/base/007/text'
sites = join(base+'digest',text,'sites')

schema = 'vendor/kernel/schema/'
def select(file, *names):
    # Keep a whole snapshot on disk. Avoid pulling unrelated schema
    # generators and their symbol dependencies into this scratch join.
    parts = re.split(r'(?m)(?=^fn |^pub fn )',join(file))
    return ''.join(part.split('@export_abi')[0] for part in parts
                   if any(part.startswith('fn '+name+'(') for name in names))

ascii_eq=join(base+'ascii').split('@export_abi\npub fn base_percent_custom')[0].split('@export_abi',1)[1]
words = join(text,schema+'types',schema+'common').split('@export_abi\nfn test_sc_unicode')[0]+select(schema+'paint_order','sc_button_policy')+select(schema+'enums','sc_image_edges')
words+=join("vendor/engine/core-plan/native/words","vendor/engine/core-plan/sites/clock")
numbers = join('vendor/base/libm/integral',base+'fields',base+'number','vendor/engine/stdlib/records')+join('vendor/engine/stdlib/time').split('@export_abi\nfn stdlib_calendar_diff')[0]
scene = ascii_eq+select('vendor/scene/reorder_payload','scene_utf8')+join(base+'codec','vendor/scene/types','vendor/scene/bytes','vendor/scene/shadow','vendor/scene/motion')
md = join(*(('vendor/markdown/'+f) for f in 'offsets video unicode base block dest inline url segment style json atoms pieces reply wire values edit newline selection stream entry'.split()))
scene+=select(schema+'scroll_edge','sc_unpack')
def engine():
    return join(base+'digest')+words+numbers+scene+md+join('../types','video','sites','publication_helpers','carried','controls','effects','projection','markdown','sides')
