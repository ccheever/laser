"""Cross-check result logs before claiming the parser group's progress."""
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re

group = Path(__file__).resolve().parents[1]
def pin(name,key):
    root=os.environ.get("KPORT")
    start = Path(name).read_text().strip()
    end = (Path(root)/name).read_text().strip() if root and (Path(root)/name).exists() else os.environ[key]
    assert start==end, f"{name} changed from {start} to {end} during the check"
    return start

def read(name,pattern):
    log=Path(name).read_text()
    m=re.search(pattern,log)
    assert m, name
    return tuple(map(int,m.groups()))

approved,sites,residual=read("native.log",r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual")
assert sites==approved+residual and approved and "LEAN CHECKED" in Path("verify.log").read_text()
assert (approved,sites)==read("wasm.log",r"LEAN (\d+)/(\d+)")
vectors,=read("vectors.log",r"(\d+) reference CST vectors")
tests,total=read("parity.log",r"(\d+)/(\d+) passed")
assert tests==total and tests>=94
blocks,errors=read('control.log',r'(\d+) block vectors, (\d+) diagnostic vectors')
uses,=read('control.log',r'(\d+) use vectors')
assert (uses,)==read("installed-matches.log",r"(\d+) use vectors")
assert (uses,63,99)==read("wasm.log",r"(\d+) Wasm import lines, (\d+) names, (\d+) short loans matched")
assert Path("uses.bin").read_bytes()==Path("match_probe/uses.bin").read_bytes()
names,=read("control.log",r"(\d+) name vectors")
expected,=read("control.log",r"(\d+) expectation vectors")
duplicates,=read("control.log",r"(\d+) duplicate vectors")
declarations,=read("control.log",r"(\d+) declaration vectors")
assert (declarations,)==read("installed-matches.log",r"(\d+) declaration vectors")
assert (320,24)==read("wasm.log",r"(\d+) Wasm declaration completions, (\d+) short loans matched")
assert Path("declarations.bin").read_bytes()==Path("match_probe/declarations.bin").read_bytes()
args,=read("control.log",r"(\d+) argument vectors")
after_else,=read("control.log",r"(\d+) else vectors")
margins,multiline=read("control.log",r"(\d+) margin vectors, (\d+) multiline")
retired,=read("control.log",r"(\d+) retired view vectors")
resolved,=read("control.log",r"(\d+) resolution vectors")
assert (resolved,)==read("installed-matches.log",r"(\d+) resolution vectors")
assert (resolved,56,60)==read("wasm.log",r"(\d+) Wasm resolution plans, (\d+) diagnostics, (\d+) short loans matched")
assert Path("resolve.bin").read_bytes()==Path("match_probe/resolve.bin").read_bytes()
assert resolved==128
assert margins==60 and multiline>0 and retired==6
assert args==58 and after_else==9 and declarations==140
assert expected==145 and duplicates==10
assert blocks==78 and errors==65 and uses==99 and names==120
repairs={name:read("repairs.log",rf"(\d+) {name} vectors")[0] for name in ("method","number","hint")}
assert repairs=={"method":36,"number":38,"hint":21}
negative=Path("negative.log").read_text().splitlines()
assert len(negative)>=458 and all(x.endswith(" rejected") for x in negative)
deployed=Path("work/contract/syntax/src")
assert (12,6)==read("wasm.log",r"(\d+) Wasm expression effects, (\d+) short loans matched")
assert (group/"oracle/publication.rs").read_text() in (deployed/"parser.rs").read_text()
assert (128,24)==read("wasm.log",r"(\d+) Wasm declaration conflict probes, (\d+) file outcomes matched")
assert (group/"oracle/printed.rs").read_text() in (deployed/"parser.rs").read_text()
assert (22,10,69,5,37)==read("wasm.log",r"(\d+) Wasm spellings, (\d+) duplicates, (\d+) indents, (\d+) required blocks, (\d+) short loans matched")
assert (expected,)==read("installed-matches.log",r"(\d+) expectation vectors")
assert (duplicates,)==read("installed-matches.log",r"(\d+) duplicate vectors")
for capture in ("expected.bin","dups.bin"):
    assert Path(capture).read_bytes()==Path("match_probe",capture).read_bytes()
assert (group/"oracle/heads.rs").read_text() in (deployed/"parser.rs").read_text()
assert (47,6,8)==read("wasm.log",r"(\d+) Wasm declaration heads, (\d+) timelines, (\d+) short loans matched")
assert (64,48,110)==read("projections.log",r"(\d+) coordinate pairs, (\d+) event selections, (\d+) type displays matched")
assert (deployed/"cst_build.rs").read_bytes()==(group/"oracle/cst_build.rs").read_bytes()
for name in ("grammar_table.rs","lex_raw.rs","lexer.rs"):
    assert (deployed/name).read_bytes().endswith((group.parent/"oracle/adapter"/name).read_bytes())
integrated=Path("integrated.log").read_text()
assert 'allowlist_regressions.rs' in integrated
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed; 0 failed;',integrated)))==168
wasm,nodes=read("wasm.log",r"(\d+) Wasm trees, (\d+) nodes matched")
assert wasm==vectors
assert (vectors,)==read("wasm.log",r"(\d+) Wasm geometry reports")
edited,=read("vectors.log",r"(\d+) public CST queries")
assert edited==266 and (edited,)==read("wasm.log",r"(\d+) Wasm public CST queries matched")
assert (group/"oracle/public_tree.rs").read_text() in (deployed/"cst.rs").read_text()
for call in ("cs_lex_cst","cs_measure_edit_geometry","cs_cst_query"):
    assert "syntax_ffi::"+call+"(" in (deployed/"cst.rs").read_text()
closed,=read("control.log",r"(\d+) file close vectors")
literals,=read("control.log",r"(\d+) literal line vectors")
signatures,=read("control.log",r"(\d+) signature vectors")
assert (signatures,)==read("installed-matches.log",r"(\d+) signature vectors")
assert Path("signatures.bin").read_bytes()==Path("match_probe/signatures.bin").read_bytes()
assert (signatures,42,37,79)==read("wasm.log",r"(\d+) Wasm signatures, (\d+) parameters, (\d+) errors, (\d+) short loans matched")
assert (group/"oracle/signatures.rs").read_text() in (deployed/"parser.rs").read_text()
requests,=read("control.log",r"(\d+) node vectors")
statements,=read("control.log",r"(\d+) statement vectors")
assert statements==115
branches,=read("control.log",r"(\d+) branch vectors")
assert branches==87
assert (branches,)==read("installed-matches.log",r"(\d+) branch vectors")
assert Path("branches.bin").read_bytes()==Path("match_probe/branches.bin").read_bytes()
assert (branches,40)==read("wasm.log",r"(\d+) Wasm branch vectors, (\d+) completed chains matched")
assert (12,)==read("wasm.log",r"(\d+) Wasm conditional suffixes matched")
matches,=read("control.log",r"(\d+) match vectors")
assert matches==91
assert (args,)==read("installed-matches.log",r"(\d+) argument vectors")
assert (after_else,)==read("installed-matches.log",r"(\d+) else vectors")
assert (literals,)==read("installed-matches.log",r"(\d+) literal line vectors")
assert (literals,76,114)==read("wasm.log",r"(\d+) Wasm literal lines, (\d+) rows, (\d+) short loans matched")
assert (group/"oracle/literals.rs").read_text() in (deployed/"parser.rs").read_text()
for binary in ("args.bin","after_else.bin","literals.bin"):
    assert Path(binary).read_bytes()==Path("match_probe",binary).read_bytes()
assert (group/"oracle/calls.rs").read_text() in (deployed/"parser.rs").read_text()
assert (args,171,144)==read("wasm.log",r"(\d+) Wasm argument lists, (\d+) arguments, (\d+) short loans matched")
assert (matches,)==read("installed-matches.log",r"(\d+) match vectors")
assert Path("matches.bin").read_bytes()==Path("match_probe/matches.bin").read_bytes()
intervals,emitted=read("control.log",r"(\d+) interval vectors, (\d+) emitted")
assert (intervals,emitted)==(979,345)
assert (intervals,emitted)==read("wasm.log",r"(\d+) Wasm interval probes, (\d+) emitted")
grammar=(deployed/"parser/blocks.rs").read_text()
assert (group/"oracle/matches.rs").read_text() in grammar
assert (group/"oracle/branches.rs").read_text() in grammar
assert (78,11,56)==read("wasm.log",r"(\d+) Wasm block requests, (\d+) short loans, (\d+) discarded items matched")
assert (group/"oracle/body.rs").read_text() in grammar
assert (group/"oracle/discard.rs").read_text() in grammar
assert (64,)==read("wasm.log",r"(\d+) Wasm discard frames and depth restorations matched")
assert "syntax_ffi::cs_p_interval_mark(" in grammar and "syntax_ffi::cs_p_interval_end(" in grammar
assert (14,9)==read("wasm.log",r"(\d+) Wasm line operations, (\d+) binder sequences matched")
assert "syntax_ffi::cs_p_line(" in grammar and "syntax_ffi::cs_p_option_binder(" in grammar
assert (group/"oracle/position.rs").read_text() in (deployed/"parser.rs").read_text()
assert (40,485)==read("wasm.log",r"(\d+) Wasm word probes, (\d+) positions matched")
assert (100,93)==read("wasm.log",r"(\d+) Wasm token expectations, (\d+) short loans matched")
assert "syntax_ffi::cs_p_consume(" in (deployed/"parser.rs").read_text()
assert (38,74,60,6,36)==read("wasm.log",r"(\d+) Wasm spelling cases, (\d+) numbers, (\d+) margins, (\d+) retired views, (\d+) method edits matched")
assert (group/"oracle/extent_loan.rs").read_text() in (deployed/"parser.rs").read_text()
assert (group/"oracle/record.rs").read_text() in (deployed/"parser/expr.rs").read_text()
assert (8,)==read("wasm.log",r"(\d+) Wasm span and extent cases matched")
repair=(deployed/"parser/migration.rs").read_text()
assert (group/"oracle/repair_adapter.rs").read_text() in repair
for adapter in ("session.rs","outcome.rs"):
    assert (group/"oracle"/adapter).read_text() in repair
assert "crate::migrate::apply_edits" not in repair and ".sort_by" not in repair
assert "syntax_ffi::cs_p_retired_id(" in (deployed/"parser.rs").read_text()
assert (16,)==read("installed-matches.log",r"(\d+) raw and normalized file sessions matched")
assert (29,)==read("wasm.log",r"(\d+) Wasm parser session cases matched")
for call in ("cs_p_optional_pass","cs_p_recovery_result","cs_p_attribute_boundary",
             "cs_p_boot","cs_p_session_open","cs_p_session_finish","cs_p_file_request",
             "cs_p_apply_optional","cs_p_margin_map"):
    assert "syntax_ffi::"+call+"(" in repair
assert (group/"oracle/attributes.rs").read_text() in (deployed/"parser.rs").read_text()
assert (group/"oracle/resolve.rs").read_text() in (deployed/"parser.rs").read_text()
assert (group/"oracle/recover.rs").read_text() in (deployed/"parser.rs").read_text()
assert (group/"oracle/imports.rs").read_text() in (deployed/"parser.rs").read_text()
assert (group/"oracle/elements.rs").read_text() in (deployed/"parser.rs").read_text()
assert (64,)==read("installed-matches.log",r"(\d+) element lines matched")
assert (36,28,42)==read("wasm.log",r"(\d+) Wasm element requests, (\d+) names, (\d+) short loans matched")
assert (70,)==read("installed-matches.log",r"(\d+) numeric attribute results matched")
assert (48,20,5)==read("wasm.log",r"(\d+) Wasm numeric folds, (\d+) unit checks, (\d+) short loans matched")
assert (10,108)==read("installed-matches.log",r"(\d+) optional rewrites, (\d+) attribute ends matched")
assert Path("repair_probe/stock/answers").read_bytes()==Path("repair_probe/installed/answers").read_bytes()
assert (27,440)==read("wasm.log",r"(\d+) Wasm recovery outcomes, (\d+) attribute boundaries matched")
assert (group/"oracle/margins.rs").read_text() in repair
assert (120,65)==read("wasm.log",r"(\d+) Wasm name cases, (\d+) short loans matched")
assert (deployed/"parser/names.rs").read_bytes()==(group/"oracle/names.rs").read_bytes()
assert "self.read_name(4)" in (deployed/"parser/names.rs").read_text()
assert "fn peek_past_newlines" not in grammar
assert "fn record(" not in grammar
assert "fn stmt_if_kw(" not in grammar and "syntax_ffi::cs_p_if_suffix(" in grammar
assert (statements,53,1)==read("wasm.log",r"(\d+) Wasm statement requests, (\d+) closes, (\d+) cancelled")
for call in ("cs_p_statement","cs_p_statement_close"):
    assert "syntax_ffi::"+call+"(" in (deployed/"parser.rs").read_text()
assert "fn stmt_inner(" not in (deployed/"parser.rs").read_text()
assert requests==88 and (requests,)==read("wasm.log",r"(\d+) Wasm node requests")
assert "syntax_ffi::cs_p_node(" in (deployed/"parser.rs").read_text()
assert "fn node_inner(" not in (deployed/"parser.rs").read_text()
assert signatures==54 and literals==126
assert closed==66
assert (closed,)==read("wasm.log",r"(\d+) Wasm file close streams")
assert (errors,)==read("wasm.log",r"(\d+) Wasm diagnostic streams")
assert (deployed/"parser.rs").read_bytes().endswith((group/"oracle/file.rs").read_bytes())
assert "syntax_ffi::cs_is_reserved(" in (deployed/"parser/names.rs").read_text()
assert "syntax_ffi::cs_p_property_errors(" in (deployed/"parser.rs").read_text()
assert "ordered_errors(Some(n), rows)" in (deployed/"parser/migration.rs").read_text()
generated,leaves,green,refused=read("generated.log",r"(\d+) CST and partial parse comparisons, (\d+) leaves, (\d+) nodes, (\d+) refusals")
assert generated==1000000 and leaves>generated and green>=generated and 0<refused<generated
sessions,rewrites,accepted=read("generated.log",r"(\d+) session comparisons, (\d+) optional rewrites, (\d+) accepted attributes")
assert sessions==1000000 and 0<rewrites<sessions and 0<accepted<sessions
omitted,changed,panics=read("omissions.log",r"(\d+) omissions detected, (\d+) output differences and (\d+) panics")
assert omitted==changed+panics==len((group/"oracle/omissions/targets.txt").read_text().splitlines())
result={
 "scope":"cursor. K builds CST intervals, projects leaves, queries edited trees and measures edit geometry, dispatches view nodes and statement heads and conditional suffixes, checks item ends, checks names and property placement, handles import rows, call arguments, literal and element lines, recovers from rejected declarations, resolves free calls and methods, owns migration sessions, applies optional rewrites, selects margin map entries, produces source repairs, and orders file and lexer diagnostics. Rust still parses the full grammar.",
 "host":platform.platform(),"rustc":Path("rustc").read_text().strip(),"compiler_pin":pin("compiler-pin","K_PIN"),"exact3_pin":pin("exact3-pin","EXACT3_PIN"),
 "module_sha256":sha256(Path("syntax.lsrk").read_bytes()).hexdigest(),
 "vectors_sha256":{file:sha256(Path(file).read_bytes()).hexdigest() for file in ("trees.bin","edited.bin","digits.bin","methods.bin","hints.bin","blocks.bin","errors.bin","uses.bin","names.bin","expected.bin","dups.bin","declarations.bin","args.bin","after_else.bin","margins.bin","retired.bin","resolve.bin","closing.bin","literals.bin","signatures.bin","nodes.bin","statements.bin","branches.bin","matches.bin","intervals.bin")},
 "rungs":{
 "1":{"commands":["laser verify syntax.lsrk --lean --target=native64","laser build syntax.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libsyntax.a"],
      "sites":sites,"approved":approved,"residual":residual},
 "2":{"commands":["cargo build --offline --locked --release -p contract-syntax","./trees","./repairs","./control","python3 oracle/pack.py","laser test cursor_tests.lsrk","python3 oracle/negative.py"],
      "tests":tests,"cst_vectors":vectors,"public_queries":edited,"geometry_vectors":vectors,"repair_vectors":repairs,"block_vectors":blocks,"diagnostics":errors,"file_close":closed,"literal_lines":literals,"node_requests":requests,"statements":statements,"branches":branches,"matches":matches,"intervals":intervals,"emitted":emitted,"signatures":signatures,"use_declarations":uses,"names":names,"expectations":expected,"duplicate_messages":duplicates,"declarations":declarations,"arguments":args,"after_else":after_else,"margins":margins,"multiline_margins":multiline,"retired_views":retired,"resolved_calls":resolved,"mutations_rejected":len(negative)},
 "3":{"commands":["python3 ../oracle/adapter/install.py","python3 oracle/install.py","cargo test --offline --locked -j 1 -p contract-syntax -p contract-validate","source ../oracle/adapter/compare.sh","source oracle/check_matches.sh","bash omissions.sh $work","source oracle/generated.sh"],
      "file_sessions":16,"generated":{"sessions":sessions,"optional_rewrites":rewrites,"accepted_attributes":accepted,"inputs":generated,"leaves":leaves,"nodes":green,"refusals":refused},
      "omissions":{"detected":omitted,"differences":changed,"panics":panics},
      "installed_expectations":expected,"installed_duplicates":duplicates,"installed_signatures":signatures,"installed_call_plans":resolved,"installed_imports":uses,"installed_declarations":declarations,"installed_literals":literals,"installed_elements":64,"numeric_attributes":70,
      "installed_match_vectors":matches,"installed_branch_vectors":branches,"installed_argument_lists":args,"installed_else":after_else,"optional":10,"attribute_ends":108,"coordinate_pairs":64,"event_selections":48,"type_displays":110,"contract-syntax":167,"contract-validate":1}},
 "wasm":{"commands":["laser build syntax.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_p_span_map --wasm-export laser_cs_p_store_extent --wasm-export laser_cs_p_extent_close --wasm-export laser_cs_p_file_request --wasm-export laser_cs_p_session_open --wasm-export laser_cs_p_session_finish --wasm-export laser_cs_p_boot --wasm-export laser_cs_p_retired_id --wasm-export laser_cs_p_apply_optional --wasm-export laser_cs_p_margin_map --wasm-export laser_cs_p_expr_effects --wasm-export laser_cs_p_decl_conflict --wasm-export laser_cs_p_file_outcome --wasm-export laser_cs_p_spelling --wasm-export laser_cs_p_repeated --wasm-export laser_cs_p_indent --wasm-export laser_cs_p_required --wasm-export laser_cs_p_signature_step --wasm-export laser_cs_p_decl_head --wasm-export laser_cs_p_timeline_row --wasm-export laser_cs_p_call_plans --wasm-export laser_cs_p_method_error --wasm-export laser_cs_p_decl_result --wasm-export laser_cs_p_import_line --wasm-export laser_cs_p_element_next --wasm-export laser_cs_p_element_name --wasm-export laser_cs_p_literal_step --wasm-export laser_cs_p_attr_fold --wasm-export laser_cs_p_attr_unit --wasm-export laser_cs_p_call_step --wasm-export laser_cs_p_optional_pass --wasm-export laser_cs_p_recovery_result --wasm-export laser_cs_p_attribute_boundary --wasm-export laser_cs_p_position --wasm-export laser_cs_p_lookahead --wasm-export laser_cs_p_word --wasm-export laser_cs_p_side_frame --wasm-export laser_cs_p_if_return --wasm-export laser_cs_p_if_chain --wasm-export laser_cs_p_if_then --wasm-export laser_cs_p_body_step --wasm-export laser_cs_cst_query --wasm-export laser_cs_p_source_text --wasm-export laser_cs_p_method_plan --wasm-export laser_cs_p_view_plan --wasm-export laser_cs_p_name_policy --wasm-export laser_cs_p_read_key --wasm-export laser_cs_p_named_row --wasm-export laser_cs_is_platform --wasm-export laser_cs_timer_hint --wasm-export laser_cs_unique_attrs --wasm-export laser_cs_p_duplicate_attr --wasm-export laser_cs_section_hint --wasm-export laser_cs_reserved_message --wasm-export laser_cs_p_consume --wasm-export laser_cs_p_line --wasm-export laser_cs_p_option_binder --wasm-export laser_cs_p_if_suffix --wasm-export laser_cs_p_interval_mark --wasm-export laser_cs_p_interval_end --wasm-export laser_cs_p_merge_refusals --wasm-export laser_cs_p_file_refusals --wasm-export laser_cs_p_property_errors --wasm-export laser_cs_is_reserved --wasm-export laser_cs_build_cst --wasm-export laser_cs_cst_address --wasm-export laser_cs_p_statement --wasm-export laser_cs_p_statement_close --wasm-export laser_cs_p_node --wasm-export laser_cs_lex --wasm-export laser_cs_lex_cst --wasm-export laser_cs_measure_edit_geometry --wasm-export laser_cs_wrap_diff_lines --wasm-export laser_cs_scan_raw","node oracle/wasm.js","node oracle/session.js"],"sessions":29,"locations":8,
         "expression_effects":12,"short_effects":6,"conflicts":128,"file_outcomes":24,"spellings":22,"duplicates":10,"indents":69,"required_blocks":5,"short_prints":37,"signatures":signatures,"parameters":42,"signature_errors":37,"short_signatures":79,"declaration_heads":47,"timelines":6,"short_heads":8,"plans":resolved,"method_diagnostics":56,"short_plans":60,"declaration_completions":320,"short_declarations":24,"imports":uses,"import_names":63,"short_imports":99,
         "element_requests":36,"element_names":28,"short_elements":42,"literal_lines":literals,"literal_rows":76,"short_literals":114,
         "numeric_folds":48,"unit_checks":20,"short_units":5,"argument_lists":args,"argument_count":171,"short_arguments":144,
         "blocks":78,"short_blocks":11,"discarded_items":56,"edited":edited,"spelling_cases":38,"numbers":74,"margins":60,"retired_views":6,"methods":36,"name_cases":120,"short_names":65,"token_expectations":100,"short_tokens":93,"line_modes":14,"binder_ids":9,"suffixes":12,"intervals":intervals,"emitted":emitted,"statement_requests":statements,"statement_closes":53,"cancelled":1,"node_requests":requests,"trees":wasm,"nodes":nodes,"geometry":vectors,"file_close":closed,"diagnostics":errors}}
(group/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
print(f"{tests} parity checks, {vectors} trees, {len(negative)} mutations, {approved}/{sites} Lean sites, 168 integrated tests")
