// Read-only inspection for this project's protocol-21 Wasm ABI.
import { Contract, Networks, rpc } from "@stellar/stellar-sdk";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const [id, artifact] = process.argv.slice(2);
const server = new rpc.Server("https://soroban-testnet.stellar.org");
if ((await server.getNetwork()).passphrase !== Networks.TESTNET) {
  throw new Error("Expected Testnet");
}
const key = new Contract(id).getFootprint();
const { entries, latestLedger } = await server.getLedgerEntries(key);
if (entries.length !== 1) throw new Error("Instance missing or archived");
const executable = entries[0].val.contractData().val().instance().executable();
console.log("Testnet ledger", latestLedger);
console.log("Executable", executable.switch().name);
if (executable.switch().name !== "contractExecutableWasm") {
  throw new Error("Expected a direct Wasm executable. Inspect any indirection separately.");
}
const deployed = executable.wasmHash().toString("hex");
const bytes = readFileSync(artifact);
const local = createHash("sha256").update(bytes).digest("hex");
console.log("Instance hash", deployed);
console.log("Artifact hash", local);
if (local !== deployed) throw new Error("Artifact mismatch");
const imports = WebAssembly.Module.imports(new WebAssembly.Module(bytes));
const upgrades = imports.filter(i => i.module === "l" && i.name === "6");
console.log("update_current_contract_wasm imports", upgrades.length);
if (upgrades.length) throw new Error("Review all paths and authorizations to l.6");
