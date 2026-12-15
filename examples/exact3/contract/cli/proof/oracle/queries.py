"""Stage the dependency groups' published K selectors for the Rust projection."""
from pathlib import Path
import shutil
parts="""syntax/shared syntax/lex/lib syntax/lex/text syntax/lex/grammar_table syntax/tree/state
lower/foundation/bytes lower/foundation/style_table lower/foundation/style_names
lower/expressions/commands lower/tags/tables lower/tags/lookup lower/tags/valued
plan/types plan/semantics/sources types/shared types/lead/frame types/lead/records lower/locales/cldr lower/locales/formats""".split()

def stage_queries(root,work):
    vendor=root/'vendor'
    for part in ('fields','cursor','radix','number','text'):
        shutil.copy(vendor/'base'/(part+'.lsrk'),work)
    # Inline text so certify no_alloc sees its callees. Only proof exports its ABI.
    sources=[
             'from "cursor.lsrk" import base_append',
             'from "radix.lsrk" import base_nibble, base_padded',
             'from "number.lsrk" import base_digits',(vendor/"base/text.lsrk").read_text().replace("@export_abi\n","").expandtabs(2)]
    for part in parts:
        module=(vendor/(part+'.lsrk')).read_text().expandtabs(2)
        sources.append('\n'.join(line for line in module.splitlines() if not line.startswith('from ')))
    (work/'queries.lsrk').write_text('\n'.join(sources)+'\n')
