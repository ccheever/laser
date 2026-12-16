"""Small targeted cases plus deterministic boundary and truncation probes."""
import random,struct
from pathlib import Path
lines=r'''tap "a"
tap "a" hover
tap "a" dblclick
tap "a" contextmenu
tap "a" modifiers "Shift+Meta"
tap "a" into "key"
tap "a" pinch 0.1 at -2 0
tap "a" pinch 0
tap "a" history -1
tap "a" history 0
tap "a" wheel -2 5
tap "a" drag 1 -2 press 3 over 4 hold 5 from 6 -7 mouse into keyboard during "tree" "clock +1"
tap "a" drag to "b" at -2 0
tap "a" drag 0 1 during "screenshot x over"
tap "a" drag 0 1 during "logs" hold
tap "a" drag 1 1 mouse mouse
tap "a" drag 1 1 over 1 over 1
type "a" "text" append
type "a" key "a" down
type "a" key "b" up for
type "a" key "b" for -1
type "a" key "b" for 0
type "a" key "b" for 2 up
type "a" paste "xyz"
type "a" copy
type "a" cut
pick "a" "b" "c"
pick "a" cancel
authorize
authorize cancel
authorize no
clock held x y 1s
clock held 2 ms
clock held 1 xx
clock 5
clock +2 real
clock data
clock settle
clock until state rows.2.x == -1 within 3600000
clock until state x == false within 3600001
clock until state x == "é" within 0
clock until state x == 3 after 2
clock until state x == 1 within 1
clock until state x == none
clock until state x.1e-1
clock until state x.-
fold 0
fold 180
fold -1
fold 180.1
rotate portrait
rotate landscapeLeft
rotate wrong
size 1200x800
size 0x9
resize 10x0
resize 10x4294967295
size 10x4294967296
size 10x1x
resize 1.1x2
resize 1x1
epoch now
epoch "2026-12-01"
epoch "2026-12-01T"
epoch "2026-12-01n"
epoch "20261201"
epoch 0
epoch 1.2
locale "fr"
time-zone "UTC"
at "/x"
at "x"
fresh
fresh ""
fresh "file"
before data
prefer foo.bar "w"
prefer x 1
prefer x y
fail fetch "a"
fail fetch "a" as timeout times 1
fail fetch "a" times 4294967295
fail fetch "a" as foo
fail fetch "a" times 0
fail call "x" as unknown-source times 1
fail call "x" as invalid
fail call "x" as unavailable times 0
pass fetch "x"
answer fetch "x" method GET with 200
answer fetch "x" with 204 "x"
answer fetch "x" with 200 header "Content-Type" "x" header "Y" "v" {"é":1.00}
answer fetch "x" with 200 header "bad?" "x"
answer fetch "x" with 200 header "" "x"
answer fetch "x" with 200 header "x" "\n"
answer fetch "x" with 200 [1.50,-2,true,null,{"a":"b"}]
request POST "/x" {"x":["a\n",null,1.00,-3]} as grace expect 599
request DELETE "https://x" as "a" expect 100
request GET "http://x" as ""
request PATCH "/x" false expect 600
request GET "/x" expect 99
request POST "bad"
request PUT "/" true
request bad "/"
expect request GET "x"
expect request PUT "/" {"a":-1.0}
expect request PUT "/" [1,]
expect request PUT "/" {"a" 0}
expect request PUT "/" [1 2]
expect request PUT "/" -
expect request GET "x" "\n\t\"\\"
expect no requests
expect no failures
expect wakelock held
expect wakelock released
expect wakelock what
expect focused "x"
expect disabled "x"
expect enabled "x"
expect tree has "x"
expect tree missing "x"
expect tree lacks
expect tree shows
expect tree wrong
expect refusal "x"
expect checked
expect focus
expect text "x" == "x"
expect text "x" contains
expect text "x" =
expect state x == false
expect state x.2.0 >= -3
expect state x <= -1
expect state x in true false none [] -1 "text"
expect state x == 1 + 1
expect state x == [2]
expect state x == none
expect other
expect layout "x" width == -1
expect layout "x" left == -1
expect layout "x" y >= layout "b" x + 2 within 0
expect layout "x" baseline <= layout "b" baseline - 0
expect layout "x" width == layout "b" height
expect layout "x" width == layout "y" height - -2
expect layout "x" y == layout "y" top - 2 other
expect layout "x" y == layout "y" top + 2 + 1
expect layout "x" y == layout "y" top within 2 + 1
expect layout "x" y == 2 + 1
expect layout "x" y == 2 foo
expect layout "x" y == 1 within -1
expect layout "x" wrong
await keyboard overlap
await keyboard no overlap
await keyboard no x
expect sound has "a" at 1 gain 0.1 ends 3 playbackRate 2 pan -0.5 by cancelled
expect sound missing "a"
expect sound has "a" by bad
expect sound has "a" at 0 at 1
expect sound has "a" at -1
expect sound has "a" bad
expect mediasession has "play"
expect mediasession missing "stop"
expect mediasession owner == none
expect mediasession title == "hey"
expect mediasession title == none
expect mediasession missing "bad"
tap "x" mediasession "seekto" 1
tap "x" mediasession "seekforward"
tap "x" mediasession "seekbackward" -1
tap "x" mediasession "pause" 1
tap midi "x" 90 3c 00 08 4C 0e ff
tap midi "x" clock 120 0
tap midi "x" clock 0 1
tap midi "x" a
tap midi "x" 123
tap midi "x" at
tap midi "x" gg
expect midi sent "y" 90 3C 00 at -2
expect midi missing "y" 80 4c 00
expect midi bad
prefer midi.state granted midi.inputs " a, ,b " midi.outputs "x,y"
prefer midi.state prompt midi.state denied
prefer midi.inputs "" midi.inputs "a"
prefer midi.outputs ","
prefer midi.unknown
prefer midi.state bad
back
back 3
close
reload
screenshot "x"
expect perf query x == 5
expect perf evaluated "x" <= 4294967296
expect perf wrong
wrong
1'''.splitlines()
for n in [0,1,1.5,4294967295,4294967296,-1]:lines.append(f'seed {n}')
for n in [199,200,204,205,300,301,302,303,304,305,306,307,308,309,599,600,200.5]:
    lines.append(f'answer fetch "x" with {n} "a"')
cases=set()
def test(line):return 'test "run"\n  '+line+'\n'
for line in lines:
    words=line.split()
    cases.update(test(' '.join(words[:i])) for i in range(1,len(words)+1))
for body in ['size 1x1\n  size 2x2','back\n  seed 3','fail fetch "x"\n  answer fetch "x" with 200','prefer x a\n  prefer x b','close\n  prefer a b','perf','perf\n    tap "a"\n  expect perf query x <= 2','perf\n    clock data\n  expect perf built "x" == 0']:
    cases.add(test(body))
for child in ['perf\n      close','expect perf built "a" == 2','rotate portrait','fold 1','await keyboard overlap','clock held','clock +1 real','seed 1','close\n    reload']:
    cases.add(test('perf\n    '+child))
for n in ['1','1000','1001','0','1.2','2 1','1 1000 italic','400 italic','x']:
    cases.add(f'font "f":\n  {n} = "a"\n')
for host in ['web','android, ios, tvos, web, macos, linux, windows','web, web','unknown','']:
    cases.add(f'test "x" on {host}:\n  close\n')
cases.update(['test "x"','font "f"','font','font "f" = "a"','sound "a"','sound 1','size 1x1\nsize 1x1','prefer midi.state denied','answer fetch "/" with 200','test "a"\n  request POST "/" [\n    1,\n    2\n  ]\n','always "x"','after "a" "x"'])
for depth in (127,128,129):cases.add(test('request POST "/" '+'['*depth+'0'+']'*depth))
for n in (65535,65536,65537):cases.add(test('answer fetch "x" with 200 "'+'x'*n+'"'))
rng=random.Random(1017)
for _ in range(96):
    cases.add(test(rng.choice(lines)+' '+rng.choice(['-','1','x','"z"','false','==','expect'])))
with open('cases.bin','wb') as f:
    for s in sorted(cases):
        b=s.encode()
        f.write(struct.pack('<4I',len(b),1,1,7)+b)
Path('lines.txt').write_text('\n'.join(lines)+'\n')
print(len(cases),'grammar cases')
