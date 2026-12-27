// Runs the golden vectors through the compiled WASM build of kosh-core (S-01).
// Usage: node tools/wasm_check.mjs [path/to/kosh_core.wasm]
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import assert from 'node:assert/strict';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const wasmPath = process.argv[2] ?? join(root, 'target/wasm32-unknown-unknown/release/kosh_core.wasm');
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const x = instance.exports;
const enc = new TextEncoder(), dec = new TextDecoder();

function call(op, input) {
  const req = enc.encode(JSON.stringify({ op, input }));
  const p = x.kosh_alloc(req.length);
  new Uint8Array(x.memory.buffer, p, req.length).set(req);
  const out = x.kosh_eval(p, req.length);
  const len = new DataView(x.memory.buffer).getUint32(out, true);
  const json = dec.decode(new Uint8Array(x.memory.buffer, out + 4, len).slice());
  x.kosh_free(out, 4 + len);
  x.kosh_free(p, req.length);
  return JSON.parse(json);
}
const sortJ = (v) => { if (v?.journal) v.journal.sort((a, b) => (a.account + a.debit + ':' + a.credit).localeCompare(b.account + b.debit + ':' + b.credit)); if (v && typeof v === 'object') for (const k of Object.keys(v)) if (v[k] === null) delete v[k]; return v; };

let n = 0;
const FILES = [['line_and_sale.json','sale'],['cogs.json','cogs'],['post_cash_sale.json','post'],['units.json','units'],['lots.json','lots'],['returns.json','return_line'],['promotions.json','promotions'],['loyalty.json','loyalty'],['posting.json','post'],['series.json','series'],['free_qty.json','free_qty']];
for (const [file, op] of FILES) {
  const doc = JSON.parse(readFileSync(join(root, 'vectors', file), 'utf8'));
  for (const c of doc.cases) {
    assert.deepEqual(sortJ(call(op, c.input)), sortJ(structuredClone(c.expected)), `vector failed: ${c.name}`);
    n++;
  }
}
// error path and memory reuse smoke test
assert.ok(call('sale', { round_mode: 'none', lines: [{ unit_price: 1, qty_base: 1, factor: 0, discount: 0, rate_bps: 0, inclusive: false }] }).error);
for (let i = 0; i < 20000; i++) call('cogs', { total_cost: 100000, qty_base: 7, received_qty_base: 999 });
console.log(`WASM OK: ${n} vectors identical to the oracle; ${wasmPath.split('/').pop()} = ${readFileSync(wasmPath).length} bytes; node ${process.version}`);
