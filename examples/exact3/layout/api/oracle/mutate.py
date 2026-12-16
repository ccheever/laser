"""Refuse each executable mutant with a mismatch against a Rust answer."""
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from threading import Event
import os
import re
import subprocess
from laser_tests import laser_test
from run import API, OUT, RUST, SOURCES, build, join, run
from sweeps import sweep

# Each source span must occur exactly once. A failed build never counts.
seeds = [
    ("node key generation", "as_u64(node.generation)<<32", "as_u64(node.generation)<<31"),
    ("fragment slot", "return la_u32_page_key_slot(id)", "return la_u32_page_key_slot(0)"),
    ("plain key", "lo: as_u64(index), hi: 0", "lo: as_u64(index), hi: 1"),
    ("scene index", "hi: as_u64(key.index)", "hi: 0"),
    ("hash seed", "LaDefaultHasher(state: 0xcbf29ce484222325)", "LaDefaultHasher(state: 0)"),
    ("hash order", "(hash^as_u64(bytes[i]))*%0x100000001b3", "(hash*%0x100000001b3)^as_u64(bytes[i])"),
    ("hash continuation", "var hash=hasher.state", "var hash: u64=0xcbf29ce484222325"),
    ("hash finish", "return hasher.state", "return 0"),
    ("mark membership", "nodes[at+1]==word and", "false and"),
    ("duplicate marks", "return LA_MARK_DUPLICATE", "return LA_MARK_INSERTED"),
    ("mark split", "marks.count=marks.count+1", "marks.count=marks.count+2"),
    ("mark clear", "marks.count=0", "marks.count=1"),
    ("mark empty", "return marks.count==0", "return marks.count!=0"),
    ("mark length", "return marks.count\n", "return 0\n"),
    ("measurement count", "source.reads+1", "source.reads+2"),
    ("source failure", "failure: source.failure", "failure: LA_LEAF_FAILURE_HAS_CHILDREN"),
    ("negative extent", "size>=0 and limits.min_content>=0", "size>=-1 and limits.min_content>=-1"),
    ("known size", "known.raw!=size", "known.raw==size"),
    ("finite ratio", "metrics.ratio>0.0", "metrics.ratio>=0.0"),
    ("fixed metrics", "has_natural_size: true", "has_natural_size: false"),
    ("definite axis", "axis==LA_HOST_AXIS_DEFINITE: return extent", "axis==LA_HOST_AXIS_DEFINITE: return 0"),
    ("maximum axis", "edge>extent: return extent", "edge>extent: return edge"),
    ("host offer", "tag: LA_AVAILABLE_DEFINITE, raw: block.extent.first", "tag: LA_AVAILABLE_MIN_CONTENT, raw: block.extent.first"),
    ("top layer", "style.position!=LA_POSITION_FIXED", "style.position==LA_POSITION_FIXED"),
    ("padding basis", "length: p.top, basis: w", "length: p.top, basis: h"),
    ("relative insets", "basis: h, ready:, reply: replies.inset_bottom", "basis: w, ready:, reply: replies.inset_bottom"),
    ("margin reset", "return la_host_px(0)", "return length"),
    ("content cap", "edge: inline_edge", "edge: 0"),
    ("atomic refusal", "if y.request!=0: return y", "if y.request!=0: style.position=pos\n\t\t\tif y.request!=0: return y"),
    ("diagnostic", "diagnostic: reply.diagnostic", "diagnostic: 0"),
    ("key tagging", "key.generation|LA_NODE_KEY_ANONYMOUS_TEXT", "key.generation"),
    ("anonymous detection", "(key.generation&LA_NODE_KEY_ANONYMOUS_TEXT)!=0", "(key.generation&LA_NODE_KEY_ANONYMOUS_TEXT)==0"),
    ("owner", "key.generation&0x7fffffff", "key.generation"),
    ("vertical writing", "return mode!=LA_WRITING_MODE_HORIZONTAL_TB", "return false"),
    ("unsupported writing", "return mode==LA_WRITING_MODE_SIDEWAYS_RL or", "return false or"),
    ("reversal", "y: not rtl", "y: rtl"),
    ("last baseline", "last and lines.last.present", "false and lines.last.present"),
    ("synthesis", "return height/2", "return height"),
    ("static offer", "return space.size", "return space.low"),
    ("static offset", "if align==LA_STATIC_ALIGNMENT_FAR: return free", "if align==LA_STATIC_ALIGNMENT_FAR: return 0"),
    ("safe offset", "if not safe or free>=0", "if not safe or free<0"),
    ("forwarding", "child_position==LA_POSITION_FIXED", "child_position!=LA_POSITION_FIXED"),
    ("gutter", "if gutter<=0: return border", "if true: return border"),
    ("dependency delta", "total.nan_lengths-old.nan_lengths+fresh.nan_lengths", "total.nan_lengths"),
    ("hint delta", "total.unproven_natural_height-old.unproven_natural_height+fresh.unproven_natural_height", "total.unproven_natural_height"),
    ("hint equality", "a.intrinsic_depends_on_block==b.intrinsic_depends_on_block", "true"),
    ("hint default", "unproven_natural_height: 1, intrinsic_depends_on_block: 1", "unproven_natural_height: 0, intrinsic_depends_on_block: 1"),
    ("basis bit", "hints.node_flags&LA_SUBTREE_HINTS_NODE_NO_OWN_INLINE_BASIS", "hints.node_flags&LA_SUBTREE_HINTS_NODE_FIXED_PX_INLINE"),
    ("fixed bit", "hints.node_flags&LA_SUBTREE_HINTS_NODE_FIXED_PX_INLINE", "hints.node_flags&LA_SUBTREE_HINTS_NODE_NO_OWN_INLINE_BASIS"),
    ("column rules", "LA_BREAK_RULES_COLUMN_CONTENT: u32=1", "LA_BREAK_RULES_COLUMN_CONTENT: u32=0"),
    ("initial credit", "remaining: units, spent: 0", "remaining: units, spent: 1"),
    ("refusal", "units>budget.remaining", "units>=budget.remaining"),
    ("saturating spend", "budget.spent=0xffffffff", "budget.spent=spent"),
    ("preferred order", "result.diagnostic=LU_NAN_INPUT", "result.diagnostic=LU_SATURATED"),
    ("finite inputs", "w==0x7f800000 or h==0x7f800000", "w==0x7f800000 and h==0x7f800000"),
    ("nonpositive", "w!=0 and h!=0", "w!=0 or h!=0"),
    ("transfer axis", "if not to_width", "if to_width"),
    ("transfer truncation", "let q=(n/d)", "let q=((n/d)+%1)"),
    ("transfer clamp", "limit=LU_MIN", "limit=LU_MAX"),
]
directory = [
    ("page presence", "return pool[as_u32(meta[page+2])+at]", "return 0"),
    ("page lengths", "return as_u32(meta[LA_PG_LIVE])", "return 0"),
    ("replacement", "pool[offset+at]=LA_PAGE_SOME|as_u64(value)", "pool[offset+at]=LA_PAGE_SOME"),
    ("insert callback", "if answer==0: return LA_PAGE_MAKE", "if answer==0: return 0"),
    ("page removal", "return la_pg_take(edit meta:, edit pool:, page:, at: as_u32(key.lo&255), trim: false)", "return 0"),
    ("page pop", "if pool[offset+at]!=0: return la_pg_take", "if false: return la_pg_take"),
    ("page iteration", "key.lo=meta[page]|as_u64(at)", "key.lo=meta[page]"),
    ("slot growth", "pool[fresh+i]=pool[old+i]", "pool[fresh+i]=0"),
    ("sparse high key", "and meta[page+1]==key.hi: return page", ": return page"),
    ("sparse lookup", "if meta[LA_PG_ROOT]==0: return 0", "if true: return 0"),
    ("dense lookup", "return as_u32(pool[offset+as_u32(number&255)])", "return 0"),
    ("release plain", "if needs_drop!=0: reply[2]=2", "if needs_drop!=0: reply[2]=1"),
    ("retire handles", "if value==0: return 1", "if value==0: return 0"),
    ("retire payload", "meta[LA_PG_LIVE]=meta[LA_PG_LIVE]-1\n\treturn value", "meta[LA_PG_LIVE]=meta[LA_PG_LIVE]-1\n\treturn value^1"),
    ("retire tail", "let value=pool[as_u32(meta[page+2])+at]", "let value=pool[as_u32(meta[page+2])]"),
    ("sparse retirement threshold", "return (la_pg_sparse_entries(meta)+255)>>8", "return (la_pg_sparse_entries(meta)+511)>>8"),
    ("dense retirement threshold", "return ((meta[LA_PG_END]+255)>>8)-meta[LA_PG_BASE]", "return 0"),
]
maps = [
    ("map probe", "if head==0: return 0", "if true: return 0"),
    ("collision resume", "let next=meta[id*3+2]\n\tif next==0: return 0", "let next=meta[id*3+2]\n\tif true: return 0"),
    ("key equality", "if equal!=0: return LA_MAP_FOUND", "if true: return LA_MAP_FOUND"),
    ("map iterator count", "return as_u64(la_map_len(meta))<<32", "return (as_u64(la_map_len(meta))+1)<<32"),
    ("map iterator exhaustion", "if left==0: return 0", "if left==0: return 1"),
    ("map iterator consumption", "((left-1)<<32)|as_u64(next)", "(left<<32)|as_u64(next)"),
    ("map equality", "if after!=0 and matched==0: return 0", "if false: return 0"),
    ("map length mismatch", "if la_map_len(meta)!=other: return 0", "if false: return 0"),
    ("map length", "return as_u32(meta[0])", "return 0"),
    ("map empty", "if la_map_len(meta)==0: return 1", "if la_map_len(meta)==0: return 0"),
    ("map enumeration", "if la_map_live(meta:, id:): return id", "if false: return id"),
    ("map rebuild", "if meta[at+1]==LA_MAP_FOUND:", "if false:"),
    ("map removal", "if not la_map_live(meta:, id:): return 0", "if true: return 0"),
    ("map head promotion", "if next==0: op=2", "if true: op=2"),
]
private = [
    ("product low digit", "lo*%(x&65535)", "lo*%(x&65534)"),
    ("product high digit", "lo*%(x>>16)", "lo*%(x>>17)"),
    ("empty token iteration","if meta.len<3: return 0\n\tvar id=after","if false: return 0\n\tvar id=after"),
    ("remove token zero","if not la_map_live(meta:, id:): return 0","if false: return 0"),
    ("map final growth","if capacity>=0x20000000: return LA_MAP_GROW|0x3fffffff","if capacity>0x20000000: return LA_MAP_GROW|0x3fffffff"),
    ("interior ring hole","if number>meta[LA_PG_END] or (number>>8)<meta[LA_PG_BASE]:","if true:"),
    ("outside dense ring","if number>meta[LA_PG_END] or (number>>8)<meta[LA_PG_BASE]:","if number>meta[LA_PG_END] and (number>>8)<meta[LA_PG_BASE]:"),
    ("lookup truncated ring","if meta.len<LA_PG_HEADER or meta[LA_PG_PAGES]==0:","if false:"),
    ("both lookup guards","if meta.len<LA_PG_HEADER or meta[LA_PG_PAGES]==0:","if meta.len<LA_PG_HEADER and meta[LA_PG_PAGES]==0:"),
    ("ring past end","while first<end:","while first<=end:"),
    ("stale empty front","if meta[LA_PG_RING+as_u32(first&63)]!=0: break","if true: break"),
    ("empty full chunk","if (meta[chunk]>>32)==0 and (number>>8)<(meta[LA_PG_END]>>8):","if false:"),
    ("demote absent pages","if page!=0:\n\t\t\tlet key=la_pg_key","if true:\n\t\t\tlet key=la_pg_key"),
    ("exact page header","if meta.len<LA_PG_HEADER: return false","if meta.len<=LA_PG_HEADER: return false"),
    ("short page count","if meta.len<LA_PG_HEADER: return 0\n\treturn as_u32(meta[LA_PG_LIVE])","if false: return 0\n\treturn as_u32(meta[LA_PG_LIVE])"),
    ("short page request","if meta.len<LA_PG_HEADER: return LA_PAGE_MORE_INDEX","if false: return LA_PAGE_MORE_INDEX"),
    ("existing page request","if page==0:\n\t\tlet next=as_u64(LA_PG_HEADER)","if true:\n\t\tlet next=as_u64(LA_PG_HEADER)"),
    ("different recycled bin","if order==8 and chunk:","if order==8 or chunk:"),
    ("same recycled bin","if order==8 and chunk:","if order!=8 and chunk:"),
    ("skip recycled chunk","if chunk and spare==0:","if chunk:"),
    ("short recycled loan","if spare>=pool.len:","if spare>pool.len:"),
    ("demotion reserve","and (key.lo>>16)!=meta[LA_PG_BASE]+64","and (key.lo>>16)!=meta[LA_PG_BASE]+65"),
    ("radix limb boundary","if bit>=64: return ((key.hi","if bit>64: return ((key.hi"),
    ("radix high branch","((key.hi>>(bit-64))&1)!=0","((key.hi>>(bit-64))&1)==0"),
    ("radix low branch","((key.lo>>bit)&1)!=0","((key.lo>>bit)&1)==0"),
    ("radix high difference","if a.hi!=b.hi:","if false:"),
    ("radix split insertion","if bit<stop: return edge","if false: return edge"),
    ("radix skip compact","if hole!=last:","if false:"),
    ("radix sole leaf","if meta[edge]==0 or meta[edge]>=LA_PG_LEAF: break","if meta[edge]==0 and meta[edge]>=LA_PG_LEAF: break"),
    ("radix retired tail","if hole!=last:", "if true:"),
    ("radix last shift", "for i in 0..<63:\n\t\tif diff<=1:", "for i in 0..<62:\n\t\tif diff<=1:"),
    ("radix last split", "for i in 0..<120:\n\t\tif meta[edge]", "for i in 0..<119:\n\t\tif meta[edge]"),
    ("radix moved root", "if hole!=last:", "if hole==last:"),
    ("map stale capacity","if (head>>32)>2: return LA_MAP_BAD","if false: return LA_MAP_BAD"),
    ("mark stop","for i in 0..<58:\n\t\tif nodes[at]<=stop","for i in 0..<57:\n\t\tif nodes[at]<=stop"),
    ("last mark split","for i in 0..<57:\n\t\t\tif (diff&split)","for i in 0..<56:\n\t\t\tif (diff&split)"),
    ("absent padding", "if length.tag==LA_LENGTH_VALUE_AUTO or not reply.value.present: return 0", "if length.tag==LA_LENGTH_VALUE_AUTO: return 0"),
    ("auto padding", "if length.tag==LA_LENGTH_VALUE_AUTO or not reply.value.present: return 0", "if not reply.value.present: return 0"),
    ("stale padding", "if length.tag==LA_LENGTH_VALUE_AUTO or not reply.value.present: return 0", "if false: return 0"),
    ("node cursor index", "reply[1]=low&0xffffffff", "reply[1]=low&0x7fffffff"),
    ("node cursor generation", "reply[2]=low>>32", "reply[2]=low>>31"),
    ("mark header", "if buf.len<2: return la_node_marks_default()", "if buf.len<=2: return la_node_marks_default()"),
    ("mark short query", "if buf.len<2: return 0\n\treturn la_bit(la_node_marks_contains", "if buf.len<2: return 1\n\treturn la_bit(la_node_marks_contains"),
    ("mark last reserve", "if words>0xfffffcff", "if words>=0xfffffcff"),
    ("mark clear vs retire", "if op==15:\n\t\t\tanswer=as_u64(la_node_marks_reclaim", "if true:\n\t\t\tanswer=as_u64(la_node_marks_reclaim"),
    ("mark single chunk", "buf.len<=6146 and buf.len>=770", "buf.len<=6146 and buf.len>770"),
    ("mark first chunk", "if op==10: return 770<<32", "if op==10: return 769<<32"),
    ("mark next chunk", "as_u64(words+768)<<32", "as_u64(words+767)<<32"),
    ("mark keep threshold", "buf.len<=6146 and", "buf.len<6146 and"),
    ("mark drop threshold", "buf.len<=6146 and", "buf.len<=6914 and"),
    ("mark saturated leaf", "if marks.count==0xffffffff: return LA_MARK_LIMIT", "if marks.count==0xffffffff: return LA_MARK_INSERTED"),
    ("mark saturated split", "if marks.count==0xffffffff or marks.entries", "if marks.entries"),
    ("mark index limit", "marks.entries>1431655763", "marks.entries>1431655764"),
    ("reserve malformed loan", "meta.len!=0 and (meta.len<3 or meta.len%3!=0)", "meta.len!=0 and meta.len<3"),
    ("publish malformed loan", "or meta.len%3!=0 or buckets.len%4!=0: return LA_MAP_BAD", "or buckets.len%4!=0: return LA_MAP_BAD"),
    ("publish bucket size", "or buckets.len%4!=0: return LA_MAP_BAD", "or false: return LA_MAP_BAD"),
    ("probe bad buckets", "if (head>>32)!=1: return LA_MAP_BAD", "if (head>>32)!=1: return 0"),
    ("rebuild high water", " or meta[1]>as_u64(capacity): return 1", ": return 1\n\tif meta[1]>as_u64(capacity): return 0"),
    ("rebuild duplicate", "if status!=0x200000000: return 1", "if status==0: return 1"),
    ("unlink before checking", "key: meta[at], op: 0, value: 0)", "key: meta[at], op:, value: next)"),
    ("unlink missing bucket", "if old!=(LA_MAP_FOUND|as_u64(id)): return 0", "if false: return 0"),
    ("reserve count", "let total=as_u64(la_map_len(meta))+%additional", "let total=additional"),
    ("reserve exact fit", "if as_u64(cap)>=total: return 0", "if as_u64(cap)>total: return 0"),
    ("reserve overflow", "if total<additional or total>0x3fffffff:", "if total>0x3fffffff:"),
    ("reserve total limit", "if total<additional or total>0x3fffffff:", "if total<additional or total>=0x3fffffff:"),
    ("descriptor doubling limit", "if grown>0xffffffff: return as_u64(minimum)", "if false: return as_u64(minimum)"),
    ("directory reply size", "reply.len<7: return 1", "reply.len<7: return 0"),
    ("retirement reply size", "reply.len<4: return 1", "reply.len<4: return 0"),
    ("release mode", "if mode>2: return LA_PAGE_LIMIT", "if mode>2: return 0"),
    ("cursor reply size", "reply.len<3: return LA_PAGE_LIMIT", "reply.len<3: return 0"),
    ("token reply size", "reply.len<2: return 4", "reply.len<2: return 0"),
    ("invalid change", "if op!=26: return 4", "if op!=26: return 0"),
    ("token limit", "if handle==0xffffffff: return 4", "if handle==0xffffffff: return 0"),
    ("idle partial chunk", "meta[LA_PG_TOP]=257", "meta[LA_PG_TOP]=1"),
    ("idle sparse pool", "if dense==0: return LA_PAGE_SOME", "if dense==0: return 0"),
    ("idle active table", "meta.len<LA_PG_HEADER or meta[LA_PG_PAGES]!=0: return 0", "meta.len<LA_PG_HEADER or meta[LA_PG_PAGES]>1: return 0"),
    ("stale map key", "or meta[id*3]!=hash", "or false"),
    ("map reuse", "meta[2]=as_u64(id)", "meta[2]=0"),
    ("map storage limit", "capacity>=0x3fffffff", "capacity>0x3fffffff"),
    ("map doubling", "as_u64(capacity<<1)", "as_u64(capacity)"),
    ("map malformed", "meta.len<3 or meta.len%3!=0 or buckets.len%4!=0: return 1", "meta.len<3 or buckets.len%4!=0: return 1"),
    ("page descriptor refusal", "if next>as_u64(meta.len):", "if next>=as_u64(meta.len):"),
    ("pool refusal", "if end>as_u64(pool.len):", "if end>=as_u64(pool.len):"),
    ("payload reserve", "if handle>=spare.len:", "if handle+1>=spare.len:"),
    ("handle reuse", "if head!=0: handle=head-1", "if head!=0: handle=count"),
    ("live limit", "if old==0 and la_pages_len(meta)==0xffffffff: return LA_PAGE_LIMIT", "if old==0 and la_pages_len(meta)==0xffffffff: return 0"),
    ("metadata limit", "if next>0xffffffff: return LA_PAGE_LIMIT", "if next>0xffffffff: return 0"),
    ("storage limit", "if end>0xffffffff: return LA_PAGE_LIMIT", "if end>0xffffffff: return 0"),
    ("mark reserve", "nodes.len-old<6", "nodes.len-old<7"),
    ("mark reclamation", "if chunks>8", "if chunks>=8"),
    ("request order", "ready==0: return 1", "ready==0: return 2"),
    ("unconstrained host", "let absent=LaOptionalUnit(present: false", "let absent=LaOptionalUnit(present: true"),
    ("authored bits", "return LaAspectRatio(width:, height:)", "return LaAspectRatio(width: width&0x7fffffff, height:)"),
    ("local flags", "total.unproven_natural_height=total.", "total.node_flags=fresh.node_flags\n\ttotal.unproven_natural_height=total."),
]


def reader(folder):
    run("rustc","--edition=2024","-Copt-level=3",f"-Lnative={folder}","-lstatic=layout",
        API/"oracle/read.rs","-o",folder/"read",cwd=RUST)


def mutations(wire, evidence=None):
    if evidence is None:
        evidence = {}
    all_cases = seeds + directory + maps + private
    assert len({name for name, _, _ in all_cases}) == len(all_cases)
    common = ["oracle/mutate.py", "core/product.lsrk", *SOURCES]
    transport = ["oracle/probe.lsrk", "oracle/storage/marks.lsrk",
                 "oracle/storage/pages.lsrk", "oracle/storage/maps.lsrk"]
    public = join(transport)
    reader_inputs = [*common, *transport, "oracle/read.rs", os.environ["LA_BINDING"],
                     wire, OUT/"marks.bin"]
    answers = {}
    # Only the map reader consumes maps.bin. The private K tests use no reader.
    for label, cases, extra in [("core", seeds, []), ("directory", directory, [OUT/"pages.bin"]),
                                ("maps", maps, [OUT/"pages.bin", OUT/"maps.bin"])]:
        answers.update(sweep(label, cases, public, reader_inputs + extra,
                             partial(run_cases, wire, cases, public), evidence))
    tests = join(["core/tests.lsrk"])
    answers.update(sweep("private", private, tests, [*common, "core/tests.lsrk"],
                         partial(run_cases, wire, private, tests), evidence))
    return answers


def run_cases(wire, cases, source):
    # Independent compiler and linker outputs. Cargo and group checks
    # run outside this phase. Keep at most two mutations in flight.
    stop = Event()

    def lane(index):
        try:
            return check_cases(wire, cases[index::2], OUT/f"mutant-{index}", source, stop)
        except Exception:
            stop.set()
            raise

    with ThreadPoolExecutor(max_workers=2) as workers:
        return {name: v for results in workers.map(lane, (0, 1)) for name, v in results.items()}


def check_cases(wire, cases, folder, source, stop):
    folder.mkdir(exist_ok=True)
    path=folder/"layout.lsrk"
    result={}
    for name,old,new in cases:
        if stop.is_set():
            break
        assert source.count(old)==1,(name,source.count(old))
        path.write_text(source.replace(old,new))
        if (name,old,new) in private:
            data=laser_test(path, expect_failure=True)
            # A missing arm can make every test appear to fail. Require
            # at least one passing control in the same three-arm run.
            assert data["failed"]>0 and data["passed"]>0,(name,data)
            assert set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"},(name,data)
            assert data["passed"]+data["failed"]==source.count("fn test_"),(name,data)
            result[name]={"failed_private_tests":data["failed"]}
        else:
            build(path,"native64",["--static-lib",folder/"liblayout.a"])
            reader(folder)
            extra=[OUT/"pages.bin"] if (name,old,new) in directory else []
            if (name,old,new) in maps:
                extra=[OUT/"pages.bin",OUT/"maps.bin"]
            p=subprocess.run([folder/"read",wire,OUT/"marks.bin",*extra],capture_output=True,text=True,timeout=60)
            mismatch=re.search(r"failed: case (\d+) input",p.stderr)
            if name=="retire tail":
                # Reading slot zero on every release double-drops handles.
                assert p.returncode and "OverflowTrap" in p.stderr and "oracle/read.rs" in p.stderr,p.stderr
                result[name]={"trap":"OverflowTrap"}
                print("rejected",name,result[name],flush=True)
                continue
            assert p.returncode and mismatch,(name,p.stderr[:600])
            label="first_mark_batch" if "input marks" in p.stderr else "first_mismatch"
            if len(extra)==2:
                assert "input maps" in p.stderr,name
                label="first_map_batch"
            elif extra:
                assert "input pages" in p.stderr,name
                label="first_page_batch"
            result[name]={label:int(mismatch[1])}
        print("rejected",name,result[name],flush=True)
    return result


if __name__=="__main__":
    os.environ["LA_BINDING"]=str(OUT/"layout.rs")
    mutations(OUT/"cases.bin")
