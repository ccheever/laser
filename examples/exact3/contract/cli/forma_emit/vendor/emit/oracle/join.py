from pathlib import Path
import shutil,re

def assemble(work, files):
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(f,work/f.name)
    shutil.copyfile('../shared.lsrk',work/'shared.lsrk')
    # Stage the lead's imports verbatim. The local diagnostics.lsrk file
    # handles Plan errors, so give the shared module a distinct basename.
    for name in ['context','compile_call','diagnostics','source_graph','source_table','ts_nodes']:
        shutil.copyfile(Path('../shared')/(name+'.lsrk'), work/('lead_'+name+'.lsrk'))
    src='''from "shared.lsrk" import CliRustOptions, CliValueCrate, CliCompileCx, CliCompileError, CliSource, CliPackage, CliSourceGraph, CliRange
from "lead_ts_nodes.lsrk" import CliTsType, CliTsNode, cli_ts_plan_node, cli_ts_checked_node, cli_ts_note, cli_ts_lookup
from "lead_context.lsrk" import CliOverlay, CliDesignOverlay, cli_context_empty, cli_overlay_set, cli_contract_text, cli_design_set, cli_design_text
from "lead_compile_call.lsrk" import CliCompileCall, CliRankedWarning, cli_compile_begin, cli_compile_resume, cli_compile_warnings
from "lead_diagnostics.lsrk" import CliDiagnosticBatch, cli_diagnostics, cli_diagnostic, cli_diagnostic_push, cli_diagnostic_write
from "lead_source_graph.lsrk" import CliGraphStart, cli_graph_begin, cli_graph_seal
from "lead_source_table.lsrk" import CliSourceUnit, CliSourceTable, cli_source_table, cli_source_append, cli_source_unit
from "text.lsrk" import base_validate, base_compare, base_scalar
from "radix.lsrk" import base_hex_digit
from "json.lsrk" import base_quote, base_unquote, base_json
from "ascii.lsrk" import base_ascii_eq
from "pull.lsrk" import base_pull
'''
    # Link just the dependency declarations used by these two queries.
    types=Path('vendor/plan/types.lsrk').read_text()
    src+=re.search('const PLAN_NONE: .*\n',types)[0]
    for name in ['PlanCode','PlanStrId','PlanIconPathId','PlanResourceSource']:
        src+=re.search('record '+name+':\n(?:\t.*\n)+',types)[0]
    src+=types[types.index('fn plan_code_fit('):types.index('fn plan_range_iter(')]
    src+=Path('vendor/plan/unsettled.lsrk').read_text().split('// A host callback')[0].replace('@export_abi\n','')
    src+=Path('vendor/plan/sources.lsrk').read_text()
    src+=Path('vendor/plan/layout.lsrk').read_text()
    return src+'\n'.join(Path(x).read_text() for x in files)
