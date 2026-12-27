// The gateway must price a sale exactly as the counter did, so it uses the same engine:
// kosh-core compiled to WASM. Re-implementing the rules here in JavaScript would guarantee
// the two drift apart, and the drift would show up as money.

import { readFileSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const WASM = process.env.KOSH_CORE_WASM ?? join(here, '../../../target/wasm32-unknown-unknown/release/kosh_core.wasm');

let instance;

async function load() {
  if (instance) return instance;
  if (!existsSync(WASM)) {
    throw new Error(
      `kosh-core WASM not found at ${WASM}. Build it with: cargo build -p kosh-core --release --target wasm32-unknown-unknown`,
    );
  }
  ({ instance } = await WebAssembly.instantiate(readFileSync(WASM), {}));
  return instance;
}

/** Call the rules engine. Returns the parsed result, or `{ error }`. */
export async function evalRules(op, input) {
  const x = (await load()).exports;
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  const req = enc.encode(JSON.stringify({ op, input }));
  const ptr = x.kosh_alloc(req.length);
  new Uint8Array(x.memory.buffer, ptr, req.length).set(req);
  const out = x.kosh_eval(ptr, req.length);
  const len = new DataView(x.memory.buffer).getUint32(out, true);
  const json = dec.decode(new Uint8Array(x.memory.buffer, out + 4, len).slice());
  x.kosh_free(out, 4 + len);
  x.kosh_free(ptr, req.length);
  return JSON.parse(json);
}
