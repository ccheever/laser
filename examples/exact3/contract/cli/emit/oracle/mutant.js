// Replay the joined K tests in a fresh instance for each kmutate trial.
const fs = require('node:fs');
const moduleBytes = fs.readFileSync('trial.wasm');
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports;
const result = e.memory.grow(1) * 65536;
// Deleting a parser exit can repeat the same error forever. Bound only
// execution, separately from compilation, and record the precise edit.
let status;
try {
    status = require('node:vm').runInNewContext('e.laser_cli_emit_trials(result)',
        {e, result}, {timeout: 15000});
} catch (error) {
    if (error.code === 'ERR_SCRIPT_EXECUTION_TIMEOUT' && process.env.EMIT_TRIAL_LOG) {
        const file = process.env.EMIT_TRIAL_FILE;
        const before = fs.readFileSync(process.env.EMIT_TRIAL_ORIGINAL, 'utf8').split('\n');
        const after = fs.readFileSync(file, 'utf8').split('\n');
        after.forEach((s, i) => {
            if (s !== before[i]) fs.appendFileSync(process.env.EMIT_TRIAL_LOG,
                JSON.stringify({file, line: i+1, before: before[i], after: s, limit_ms: 15000})+'\n');
        });
    }
    throw error;
}
const failed = new DataView(e.memory.buffer).getUint32(result, true);
if (status || failed) throw Error(`K status ${status}, failing test ${failed}`);
