"""Native paged owner, portable helper tests and a sibling build of the charge API."""
import json
from pathlib import Path
import os
import re
import shutil
from assemble import here, scratch


def source():
    schema = (here / "shared.lsrk").read_text()
    # Paged builds admit a closed module. Resolve only the referenced records.
    rows = re.findall(r"pub record Te(?:Work|Parts):\n(?:\t[^\n]+\n)+", schema)
    assert len(rows) == 2
    sections = [re.sub('^from .*\n', '', (here / f"core/{name}.lsrk").read_text())
                for name in ("work", "pages", "parts")]
    sections[0] = sections[0].split("@export_abi")[0]
    return "\n".join(rows + sections)


def owner(run):
    path = scratch / "archiver"
    path.mkdir(exist_ok=True)
    ar = path / "ar"
    if not ar.is_symlink():
        ar.symlink_to(shutil.which("llvm-ar"))
    env = dict(os.environ, PATH=f"{path}:{os.environ['PATH']}")
    (scratch / "parts.lsrk").write_text(source() + "\n" + (here / "core/owner.lsrk").read_text())
    result = json.loads(run(os.environ["LASER"], "build", "parts.lsrk", "--owner", "TePartsOwner",
                            "--paged", "--release", "--lean", "--emit-abi", "parts", "--static-lib",
                            "libparts.a", "--json", env=env))
    assert result["paged"] and result["verification_mode"] == "lean4"
    info = result["lean_ir"]
    return dict(approved=info["approved"], residual=info["total"]-info["approved"])


def sibling(run):
    graph = scratch / "sibling"
    graph.mkdir(exist_ok=True)
    for file in ("shared.lsrk", "core/work.lsrk"):
        shutil.copyfile(here / file, graph / Path(file).name)
    log = run(os.environ["LASER"], "build", "work.lsrk", "--release", "--lean", "--emit-abi",
              "graph", cwd=graph)
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", log).groups())
    return dict(approved=approved, residual=total-approved)


def vectors(name, literal, count):
    data = literal((scratch / (name+".bin")).read_bytes())
    return ("\n" + (here / f"oracle/{name}.lsrk").read_text()
            + f"\n@export_abi\nfn test_te_{name}_all() -> bool:\n\tfacets no_gc, fuel\n"
              f"\treturn te_replay_{name}(data: {data}, count: {count})\n")


def binding(run):
    run("rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=parts",
        here / "oracle/owner.rs", "-o", "owner")
    cases, cancellations = map(int, run("./owner").split())
    return dict(cases=cases, cancellations=cancellations)


def suites(assembled, counts, literal):
    yield "partcases", source()+vectors("parts", literal, counts["parts"]), [
        ("page_last", "if parts.tail==0 or parts.first!=0:", "if parts.count==0 or parts.first!=0:"),
        ("page_boundary", "if parts.tail==256:", "if parts.tail==255:"),
        ("page_borrow", "parts.full-=1", "parts.full=0"),
        ("page_offset", "as_i64(index%256)", "as_i64(index%255)"),
        ("page_limit", "if parts.count==0xffffffff:", "if parts.count==0xfffffffe:"),
        ("page_width", "charges=te_page_charges(width)", "charges=1"),
        ("page_copy", "dst[base+i]=rows.at(base+i).value", "dst[base+i]=rows.at(base).value"),
        ("page_discard", "if discard: return 0", "if discard: return -1"),
        ("page_rollback", "parts=saved", "parts.tail=0"),
        ("page_reserve", "src.len>capacity-saved.count", "src.len<capacity-saved.count"),
        ("page_replace", "rows[index]=TePartRow(value:)", "rows[index]=TePartRow(value: 0)"),
    ]
    yield "tables_replay", assembled+vectors("tables", literal, counts["tables"]), [
        ("batch", "if size>256: size=256", "if size>255: size=255"),
        ("gather_one", "if collect: size=1", "if collect: size=left"),
        ("fill", "var id=value", "var id=0"),
        ("copy", "id=src[index]", "id=src[0]"),
        ("bad_mode", "if mode>2 or", "if mode>3 or"),
        ("bad_count", "count>src.len", "count>src.len+1"),
        ("bad_pending", "cursor.pending>count-cursor.written:", "cursor.pending<count-cursor.written:"),
        ("destination", "count>dst.len-cursor.start", "count>=dst.len-cursor.start"),
        ("disabled", "if work.scheduled==0:", "if work.scheduled!=0:"),
        ("wide_charge", "if width==0: return 1", "if width==0: return 0"),
    ]
