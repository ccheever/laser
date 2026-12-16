"""Compare the actual command output branches without invoking live queue operations."""
from pathlib import Path


def source(main):
    adapter = Path('oracle/adapter/main.rs').read_text()
    def between(text, start, stop):
        i = text.index(start)
        return text[i:text.index(stop, i)]

    def finish(text, marker):
        return text[text.index(marker):].replace('std::process::exit(', 'capture_exit(')

    stock = (between(main, 'fn report_landing(', '#[cfg(test)]')
             + 'fn stock_queue(result: &QueueVerdict) {\n'
             + between(main, '            if result.landed.is_none()', '            Ok(serde_json::to_value(&result)')
             + '}\nfn stock_finish(value: &Value) {\n'
             + finish(main, '    if value.is_null() {')
             + 'fn stock_empty(pruning: Pruning, tier: Tier) -> Result<Value, String> {\n'
             + between(main, '                if pruning == Pruning::Only', '            };')
             + '}\n')
    port = ('mod serving {\nuse super::*;\n'
            + Path('oracle/adapter/loans.rs').read_text()
            + Path('oracle/adapter/rank.rs').read_text()
            + 'pub fn queue(v: &QueueVerdict) {\n'
            + between(adapter, '            for m in &v.budget_misses', '            Ok(serde_json::to_value(&v)')
            + '}\npub fn finish(value: &Value) {\n'
            + finish(adapter, '    let direct = value["record"]')
            + '}\n')
    return '\nmod output_checks {\nuse super::*;\n' + Path('oracle/diagnostics.rs').read_text() + stock + port + '}\n'
