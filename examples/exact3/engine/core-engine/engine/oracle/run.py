"""Lifecycle vectors from the public Rust entry points at the source pin."""
import json
import os
from pathlib import Path
import shutil
import stock
import struct
import sys
import check as c
import join
import ce_providers
import measure
import post
import enqueue
import pairs
import direct
import retire
import product
import initial
import clock
import turn
import resources
import saved
import selection
import configure
import query
import dispatch
import usage
from sides import literal
from stack import boolean, driver

base = Path('engine/oracle')
source = join.base + join.tabs + ce_providers.column_index() + ce_providers.kept_declaration() + ce_providers.saved_image() + join.join(*ce_providers.viewport, 'vendor/scene/types', 'vendor/scene/row_pairs', 'paint/index', 'windows/bounds', *('engine/'+Path(name).stem for name in Path('engine/join.list').read_text().splitlines()))


def harvest():
    stock.artifacts(c)
    src = c.scratch / 'capture.rs'
    shutil.copy(base / 'capture.rs', src)
    return driver(c, src, extra=('exact_location',))


def suite(text):
    cases = list(map(json.loads, text.splitlines()))
    tests = '\n' + (base / 'test.lsrk').read_text()
    tests += '\n@export_abi\nfn test_ce_activities() -> bool:\n\tfacets fuel\n'
    data = bytearray()
    queue = bytearray()
    samples = []
    reads = bytearray()
    requests = []
    for kind, *args in cases:
        if kind == 'product':
            width, height, font, error = args
            status = [None, "use a representable viewport and body font", "layout.font-range"].index(error)
            tests += f'\tif ce_product_status(width:{width},height:{height},font:{font})!={status}: return false\n'
            if error:
                tests += f'\tif not ce_test_detail(tag:{status},url:b"",expected:{literal(error.encode())}): return false\n'
        elif kind == 'tabs':
            select, mask, bit, flags, error = args
            assert error in (None, 'routes.tab: regenerate the product links with its tabs')
            tests += (f'\tif ce_product_tabs(routes:true,selected:{select},properties:{mask},bit:{bit},scanned:true,'
                      f'tabs:ce_test_tabs(flags:{literal(bytes(flags))}))!={2 if error else 0}: return false\n')
            if error:
                tests += f'\tif not ce_test_detail(tag:3,url:b"",expected:{literal(error.encode())}): return false\n'
        elif kind == 'request':
            held, op, status, trace, records = args
            requests.append(f'\tif not ce_request_probe(held:{boolean(held)},op:{op},expected:{status},trace:{trace},records:{records}): return false\n')
        elif kind == 'reads':
            reads.extend(struct.pack('<IQIQ', *args))
        elif kind == 'admit':
            width, height, font, expected = args
            samples.append((width, height, font, expected))
        elif kind == 'wake':
            session, index, payload, expected, count = args
            raw = literal(struct.pack('<7Q', *payload))
            tests += (f'\tif not ce_test_wake(session:{session},turn:{index},data:{raw},'
                      f'verdict:{expected},count:{count}): return false\n')
        elif kind == 'life':
            data.extend(struct.pack('<12I', *args))
        elif kind == 'open':
            url, before, accepted, after = args
            expected = 1 if not accepted else 2 if after != before else 3
            tests += f'\tif ce_open(routes:true,router:false,opened:{boolean(bool(before))},url:{literal(url.encode())})!={expected}: return false\n'
            if not accepted:
                tests += f'\tif not ce_test_detail(tag:4,url:{literal(url.encode())},expected:{literal(url.encode())}): return false\n'
        elif kind == 'kept':
            mode, image, path, cold, live, clean = args
            assert path == '/item/42'
            tests += (f'\tif not ce_test_image(mode:{mode},image:{boolean(image)},cold:{boolean(cold)},'
                      f'live:{boolean(live)},clean:{boolean(clean)}): return false\n')
        elif kind == 'revision':
            opened, flight, observed = args
            tests += (f'\tif ce_engine_revision(prior:2,reveals:false,held:{boolean(flight)},'
                      f'opened:{boolean(opened)},ready:{boolean(opened and not flight)},'
                      f'dialog:false,blocked_walk:false,routes:false,native:false)!={6 if observed else 0}: return false\n')
        elif kind == 'queue':
            queue.extend(bytes(args))
        elif kind == 'selection':
            mask, edits, routes = args
            a, b = boolean(bool(mask & 1)), boolean(bool(mask & 2))
            tests += f'\tif ce_edits(regions:{a},routes:{b})!={boolean(edits)}: return false\n'
            tests += f'\tif ce_routes({b})!={boolean(routes)}: return false\n'
        else:
            assert kind == 'retire' and args[0][-2:] == [True, True] and args[1] == 7
    tests += f'\treturn ce_life_trace({literal(data)})\n'
    tests += f'\n@export_abi\nfn test_ce_posted_queue() -> bool:\n\tfacets fuel\n\treturn ce_test_queue({literal(queue)})\n'
    tests += '\n@export_abi\nfn test_ce_life_samples() -> bool:\n\tfacets fuel\n'
    tests += '\tvar q: FixedArray[u64,68]=fixed_new()\n'
    for width, height, font, expected in samples:
        tests += (f'\tif ce_lifecycle_post_viewport(edit q:q.as_mut_slice(),pending:0,'
                  f'width:{width},height:{height},font:{font})!={expected}: return false\n')
    tests += '\treturn q[2]==16\n'
    assert len(requests) == 32
    tests += '\n@export_abi\nfn test_ce_requests() -> bool:\n\tfacets fuel\n' + ''.join(requests) + '\treturn true\n'
    assert len(reads) == 212 * 24
    tests += f"""
@export_abi
fn test_ce_life_read_effects() -> bool:
	facets fuel
	let data={literal(reads)}
	for i in 0..<212:
		let at=i*24
		if not ce_check_reads(flags:data.read_u32_le(at),count:data.read_u64_le(at+4),expected:data.read_u32_le(at+12),order:data.read_u64_le(at+16)): return false
	return true
"""
    return tests + measure.tests() + post.tests() + enqueue.tests() + pairs.tests() + direct.tests() + retire.tests() + product.tests() + clock.tests() + turn.tests() + saved.tests() + resources.tests() + configure.tests() + selection.tests() + query.tests() + dispatch.tests() + usage.tests()


def mutations():
    return [
        ('reserved detail extent', 'size>=SC_SHORT-pos: return false', 'size>SC_SHORT-pos: return false'),
        ('missing detail', 'if not sc_fits(pos:first,limit:SC_NONE,size:last)', 'if sc_fits(pos:first,limit:SC_NONE,size:last)'),
        ('session end header', 'log[0]>=as_u64(log.len) or as_u64(cursor)', 'log[0]>as_u64(log.len) or as_u64(cursor)'),
        ('request extent', 'or op>15: return 0', 'or op>16: return 0'),
        ('passive deadline', 'if q[0]==0 or op>=14:', 'if q[0]==0 or op>=15:'),
        ('scoped sample', 'if op<=5: return 2 // drain', 'if op<5: return 2 // drain'),
        ('release completions', 'if op==13: return 10', 'if op==13: return 9'),
        ('suspended live clock', 'if op<=5 or op==9:', 'if op<=5 or op==10:'),
        ('suspended open', 'if op==6: return 5 // launch', 'if op==6: return 4 // launch'),
        ('suspended calls', 'if op==7 or op==8:', 'if op==7 or op==9:'),
        ('suspended arm', 'if op==10: return 7 // no arm', 'if op==10: return 3 // no arm'),
        ('suspended reply', 'return 8 // session check', 'return 4 // session check'),
        ('hold completions', 'if op==13: return 9 // hold', 'if op==13: return 10 // hold'),
    ] + retire.mutations() + direct.mutations() + pairs.mutations() + enqueue.mutations() + usage.mutations() + dispatch.mutations() + query.mutations() + configure.mutations() + selection.mutations() + saved.mutations() + resources.mutations() + turn.mutations() + [
        ('session tag', 'if tag==3: return 9', 'if true: return 9'),
        ('reserve sentinel', 'if start>=SC_NONE-size:', 'if start>SC_NONE-size:'),
        ('double or copy', 'capacity<2147483647 and capacity*2>=end', 'capacity<2147483647 or capacity*2>=end'),
        ('maximum growth', 'capacity<2147483647 and', 'capacity<=2147483647 and'),
        ('empty log end', 'if cursor==0: return 0', 'if cursor!=0: return 0'),
        ('truncated session', 'if left<2 or log[cursor+2]>3:', 'if left<2 and log[cursor+2]>3:'),
        ('session cursor', 'return cursor+size', 'return size'),
        ('session turn', 'log[start]=turn', 'log[start]=turn+1'),
        ('session verdict', 'if tag>=2: row[0]=2', 'if tag>2: row[0]=2'),
        ('session payload', 'log[start+2+i]=payload[i]', 'log[start+2+i]=payload[0]'),
        ('session short loan', 'if end<=capacity:', 'if end<capacity:'),
        ('session growth', 'return capacity*2', 'return capacity*3'),
        ('tab descriptor', 'plan[18]=plan.len-26', 'plan[18]=0'),
        ('tab bit', 'if p[p[19]+i]==1: return 8192', 'if p[p[19]+i]==1: return 4096'),
        ('missing links', 'if tabs!=0: return 2', 'if tabs!=0: return 0'),
        ('unlinked routes', 'if not routes or (selected', 'if routes or (selected'),
        ('inspect plan', 'if not scanned: return 1', 'if not scanned: return 2'),
        ('negative zero', 'font&0x7fffffff', 'font&0xffffffff'),
        ('dimension before font', 'if result==CE_VIEWPORT_INVALID: return 1', 'if result==CE_VIEWPORT_INVALID: return 2'),
        ('last font', 'points<=CORE_FONT_SIZE_END', 'points<CORE_FONT_SIZE_END'),
        ('product width', 'dst[0]=w\n\tdst[1]=h', 'dst[0]=h\n\tdst[1]=h'),
        ('product font refusal', 'if result==CE_VIEWPORT_FONT_RANGE: return 2', 'if result==CE_VIEWPORT_FONT_RANGE: return 1'),
        ('location', 'if linked and router:', 'if linked or router:'),
        ('folding', 'if not native and (edits', 'if native and (edits'),
        ('viewport resource', 'if data and viewport:', 'if data or viewport:'),
        ('epoch', 'if data and uses_data:', 'if data or uses_data:'),
        ('held reveal', 'if reveals and not held:', 'if reveals or not held:'),
        ('probe after reveal', 'if prior==1: return 2\n\tif prior==2:\n', 'if prior==1: return 0\n\tif prior==2:\n'),
        ('closed revision', '\t\tif not opened: return 0', '\t\tif not opened: return 3'),
        ('dialog override', 'dialog and not held', 'dialog or not held'),
        ('blocked walk', 'if blocked_walk: return 3', 'if blocked_walk: return 0'),
        ('expire inspector', 'if routes: return 4', 'if routes: return 5'),
        ('native walk', 'if native: return 5', 'if native: return 6'),
        ('freeze frame', 'if prior==6: return 7', 'if prior==6: return 8'),
        ('return revision', 'if prior==7: return 8', 'if prior==7: return 9'),
        ('idle', 'if (facts&1)==0: return 16', 'if (facts&1)!=0: return 16'),
        ('ended clock', '(facts&4)==0: return 18', '(facts&4)!=0: return 18'),
        ('due precedence', 'if (facts&4)!=0: return 20', 'if (facts&4)==0: return 20'),
        ('redaction order', 'if (facts&2)!=0: return 14', 'if (facts&2)==0: return 14'),
        ('query drain', 'if not idle: return 1', 'if idle: return 1'),
        ('development', 'question==4 and std and development', 'question==4 and std'),
        ('no decode on empty', 'if image: return 3', 'if true: return 3'),
        ('fresh image', 'if previous==5: return 7', 'if previous!=5: return 7'),
        ('refused revision', 'refused[mid]<revision', 'refused[mid]<=revision'),
        ('flight before lookup', 'if flight: return false', 'if not flight: return false'),
        ('zero revision', 'revision!=0 and revision==shown', 'revision==shown'),
        ('native generation', 'actual==wanted', 'actual!=wanted'),
        ('native kind', 'found and kind==native', 'found or kind==native'),
        ('subnormal height', 'height==0 or height>=0x7f800000', 'height<=1 or height>=0x7f800000'),
        ('infinite width', 'width>=0x7f800000', 'width>0x7f800000'),
        ('layout refused', 'if not success: return 1\n\treturn 4', 'if success: return 1\n\treturn 4'),
        ('skip recount', 'return ce_life_valid(q) and q[2]!=0', 'return ce_life_valid(q) and q[2]==0'),
        ('unscoped read', 'if scoped: return 2', 'if not scoped: return 2'),
        ('scoped read', 'if prior[0]==0: return 2', 'if prior[0]==0: return 1'),
        ('retain prior', 'prior[1]!=0 and pending', 'prior[1]==0 and pending'),
        ('stalled prefix', 'q[3]==prior[1]: return 3', 'q[3]==prior[1]: return 0'),
        ('navigate handler', 'if start==5: return 1', 'if start==5: return 3'),
        ('journal before verdict', 'if prior==2 or prior==3: return 4', 'if prior==2 or prior==3: return 6'),
        ('rooted boot', 'if routes and rooted: return 8', 'if rooted: return 8'),
        ('reject boot', 'if success: return 10', 'if not success: return 10'),
        ('reject projection', 'if success: return 13', 'if not success: return 13'),
        ('retire before refusal', 'if prior==11: return 12', 'if prior==11: return 15'),
        ('reset covers', 'if routes: return 14', 'if not routes: return 14'),
        ('record after target', 'if prior==15: return 16', 'if prior==15: return 17'),
        ('root byte', 'url[0]!=47', 'url[0]!=46'),
        ('routed session', 'if opened: return 5', 'if opened: return 4'),
        ('unscoped', 'scoped and not key', 'scoped and key'),
        ('decoded launch', 'if success: return 4', 'if success: return 2'),
        ('account refusal', 'if not success: return 9', 'if not success: return 7'),
        ('one shot', 'dirty[0]=0', 'dirty[0]=1'),
        ('queue bound', 'if n==16: return 0', 'if n==15: return 0'),
        ('FIFO wrap', 'q[0]=slot&15', 'q[0]=slot&14'),
        ('FIFO read', 'q[0]+index', 'q[0]+0'),
        ('slot grant', 'q[0]+n)&15', 'q[0]+n)&14'),
        ('submit bypass', 'if nested_submit: return 3', 'if true: return 3'),
        ('presented storage', 'if not ce_life_valid(q): return false\n\tif accepted:', 'if not ce_life_valid(q): return true\n\tif accepted:'),
        ('regions', 'return regions or routes', 'return regions and routes'),
        ('router', 'return routes\n', 'return not routes\n'),
        ('tab selection', 'properties&allow', 'properties|allow'),
        ('retirement detaches', 'previous==1 and session', 'previous==1 and not session'),
        ('poll yield', 'if ready: return 4\n\t\treturn 6', 'if ready: return 4\n\t\treturn 5'),
        ('clock selected', 'if selected: return 1\n\t\treturn 3', 'if not selected: return 1\n\t\treturn 3'),
        ('clock suffix', 'if prior==2: return 4\n\tif prior==3:', 'if prior==2: return 0\n\tif prior==3:'),
        ('clock last', 'prior-4>=count', 'prior-4>count'),
        ('clock fired', 'not fired or not step', 'not fired and not step'),
        ('auth fence', 'if prior==0: return 1\n\tif prior==1:\n\t\tif captured', 'if prior==0: return 2\n\tif prior==1:\n\t\tif captured'),
        ('clock inquiry', 'if clock: return 2\n\t\treturn 4', 'if not clock: return 2\n\t\treturn 4'),
        ('clock refusal', 'if answer: return 5', 'if not answer: return 5'),
        ('general refusal', 'if answer: return 6', 'if not answer: return 6'),
        ('post enqueue', 'if answer: return 6\n\t\treturn 3', 'if answer: return 6\n\t\treturn 8'),
        ('captured', 'if captured and shown:', 'if captured and not shown:'),
        ('nested submit', 'if nested_submit: return 3', 'if nested_submit: return 8'),
        ('fence', 'not has_top or want!=top','has_top or want!=top'),
        ('admission', 'activity==1 and q[1]==0', 'activity==1 and q[1]!=0'),
        ('duplicate', 'if q[0]==as_u64(activity): return 0', 'if q[0]==as_u64(activity): return 256'),
        ('suspension', 'if q[0]!=0: return 3', 'if q[0]==0: return 3'),
        ('limit', 'if q[2]==16: return 4', 'if q[2]==15: return 4'),
        ('invalid sample', 'if status!=0: return status', 'if status!=0: return 4'),
        ('height bound', 'or not ce_windows_point(height): return 5', 'and not ce_windows_point(height): return 5'),
        ('zero font', 'if font==0 or', 'if font==1 or'),
        ('font bound', 'font>0x4a4ccccc: return 5', 'font>=0x4a4ccccc: return 5'),
        ('minimum dimension', 'n>=1.0 and n<', 'n>1.0 and n<'),
        ('events ahead', 'q[at+3]=pending-q[3]', 'q[at+3]=0'),
        ('dequeue', 'q[4+i]=q[8+i]', 'q[4+i]=q[4+i]'),
        ('wide pending', 'q[3]=pending', 'q[3]=as_u64(as_u32(pending))'),
        ('wide prefix', 'var left=count', 'var left=as_u64(as_u32(count))'),
        ('wide progress', 'prior[1]=pending', 'prior[1]=as_u64(as_u32(pending))'),
        ('progress', 'pending>=prior[1]', 'pending>prior[1]'),
        ('wake owner', 'return present and owner_gone', 'return present and not owner_gone'),
        ('scheduled', 'if not scheduled or', 'if scheduled or'),
        ('commit refusal', 'not accepted and not commit_refused', 'not accepted or not commit_refused'),
    ]


def main():
    if sys.argv[1:] == ['bench']:
        c.build('lifecycle', source)
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        binary = c.scratch / 'queue_bench'
        c.run('rustc', '-O', '--edition=2021', '-Awarnings', base / 'bench.rs',
              '-L', c.abi, '-lstatic=lifecycle', '-o', binary)
        print(c.run(binary), end='')
        return
    if sys.argv[1:] not in ([], ['vectors']):
        raise SystemExit('usage: engine/check.sh [vectors|bench]')
    text = (base / 'cases.jsonl').read_text()
    tests = suite(text)
    if sys.argv[1:] == ['vectors']:
        src = c.scratch / 'life_cases.lsrk'
        src.write_text(source + tests)
        print(c.run(c.laser, 'test', src), end='')
        return
    c.source_check()
    assert harvest() == text
    initial.compare(c)
    uses = (base / 'usage.jsonl').read_text()
    assert usage.capture(c) == uses
    queued = (base / 'dispatch.json').read_text()
    assert dispatch.capture(c) == queued
    answers = (base / 'query.jsonl').read_text()
    assert query.capture(c) == answers
    chosen = (base / 'selection.jsonl').read_text()
    assert selection.capture(c) == chosen
    settings = (base / 'configure.jsonl').read_text()
    assert configure.capture(c) == settings
    resource_rows = (base / 'resources.jsonl').read_text()
    assert resources.capture(c) == resource_rows
    journals = (base / 'turn.jsonl').read_text()
    assert turn.capture(c) == journals
    turns = (base / 'clock.jsonl').read_text()
    assert clock.capture(c) == turns
    transfers = (base / 'retire.jsonl').read_text()
    assert retire.capture(c) == transfers
    calls = (base / 'direct.jsonl').read_text()
    assert direct.capture(c) == calls
    matches = (base / 'pairs.jsonl').read_text()
    assert pairs.capture(c) == matches
    admissions = (base / 'enqueue.jsonl').read_text()
    assert enqueue.capture(c) == admissions
    events = (base / 'post.jsonl').read_text()
    assert post.capture(c) == events
    assert measure.capture(c) == (base / 'measure.jsonl').read_text()
    c.build('lifecycle', source)
    product.compare(c)
    decoded = saved.compare(c)
    assert usage.capture(c, adapted=True) == uses
    assert dispatch.capture(c, adapted=True) == queued
    assert query.capture(c, adapted=True) == answers
    assert selection.capture(c, adapted=True) == chosen
    assert configure.capture(c, adapted=True) == settings
    assert resources.capture(c, adapted=True) == resource_rows
    assert turn.capture(c, adapted=True) == journals
    assert clock.capture(c, adapted=True) == turns
    assert retire.capture(c, adapted=True) == transfers
    assert direct.capture(c, adapted=True) == calls
    assert pairs.capture(c, adapted=True) == matches
    assert enqueue.capture(c, adapted=True) == admissions
    assert post.capture(c, adapted=True) == events
    assert measure.capture(c, adapted=True) == (base / 'measure.jsonl').read_text()
    entry = c.replay('lifecycle', source, tests, mutations())
    counts = [json.loads(row)[0] for row in text.splitlines()]
    entry.update(
        public_observations=len(counts),
        usage_traces=len(uses.splitlines()),
        dispatches=sum(record["rows"] for record in json.loads(queued)["digests"]),
        queries=len(answers.splitlines()),
        lifecycle_requests=counts.count("request"),
        settings_traces=len(settings.splitlines()),
        selection_traces=len(chosen.splitlines()),
        saved_images=decoded,
        resource_traces=len(resource_rows.splitlines()),
        journal_traces=len(journals.splitlines()),
        clock_traces=len(turns.splitlines()),
        constructor_samples=189, generated_samples=1000000,
        layout_transfers=len(transfers.splitlines()),
        direct_calls=len(calls.splitlines()),
        row_pairs=len(matches.splitlines()),
        bare_enqueues=len(admissions.splitlines()),
        post_requests=len(events.splitlines()),
        measurements=len((base / 'measure.jsonl').read_text().splitlines()),
        read_traces=counts.count('reads'), wakes=counts.count("wake"),
        products=counts.count("product"), tabs=counts.count("tabs"),
        samples=counts.count("admit"), operations=counts.count("life"),
        queue=counts.count("queue"), revisions=counts.count("revision"),
        opens=counts.count("open"), kept=counts.count("kept"),
        selections=counts.count("selection"),
        retirement='observed public trace and private order tests')
    entry['commands'] += ['rustc engine/oracle/usage.rs with stock predicates then K',
                          'rustc engine/oracle/dispatch.rs with stock run then K in eight configurations',
                          'rustc engine/oracle/query.rs with stock sync then K in four products',
                          'rustc engine/oracle/configure.rs with stock and adapted settings with and without canvas',
                          'rustc engine/oracle/selection.rs with stock product and projection then adapter',
                          'rustc engine/oracle/image.rs with stock and adapted plan and saved answers',
                          'rustc engine/oracle/resources.rs with stock open methods and resource predicate then adapter',
                          'rustc engine/oracle/turn.rs with stock methods then adapter in eight configurations',
                          'rustc engine/oracle/clock.rs with pinned drive then adapter and liblifecycle.a',
                          'rustc viewport/oracle/sample.rs with ce_product and one million extra triples',
                          'rustc engine/oracle/retire.rs with pinned after and stock and K layout transfers',
                          'rustc engine/oracle/direct.rs with stock and adapted methods in two configurations',
                          'rustc engine/oracle/pairs.rs against stock and K row pair collectors',
                          'rustc engine/oracle/enqueue.rs with pinned and adapted bare enqueue with and without native',
                          'rustc engine/oracle/post.rs with pinned post then adapter and liblifecycle.a in four cfg combinations',
                          'rustc engine/oracle/measure.rs with pinned set_native_intrinsic then ce_measure',
                          'rustc same fixture with oracle/adapter/measure.rs and liblifecycle.a then ce_measure_k',
                          stock.description,
                          'rustc --edition=2021 engine/oracle/capture.rs against the reported artifacts']
    c.check_pins()
    c.report['passed'] = True


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        c.report['failure'] = c.failure(error)
        raise
    finally:
        if not sys.argv[1:]:
            Path('engine/evidence.json').write_text(json.dumps(c.report, indent=2)+'\n')
