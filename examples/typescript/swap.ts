import { Client } from "./bindings/dist/index.js";
import { Keypair, Networks, rpc } from "@stellar/stellar-sdk";
import { basicNodeSigner } from "@stellar/stellar-sdk/contract";

function required(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`Missing ${name}`);
  return value;
}

if (required("NETWORK") !== "testnet") throw new Error("Testnet only");
const rpcUrl = "https://soroban-testnet.stellar.org";
const server = new rpc.Server(rpcUrl);
const networkPassphrase = Networks.TESTNET;
if ((await server.getNetwork()).passphrase !== networkPassphrase) {
  throw new Error("RPC did not identify as Stellar Testnet");
}

const trader = Keypair.fromSecret(required("TRADER_SECRET"));
const publicKey = trader.publicKey();
const client = new Client({
  rpcUrl, networkPassphrase, publicKey,
  contractId: required("POOL_ID"),
  ...basicNodeSigner(trader, networkPassphrase),
});
const pool = (await client.get_pool_info()).result.unwrap();
console.log("Pool", pool);

const amount_in = BigInt(required("AMOUNT_IN"));
const amount_out_min = BigInt(required("MIN_OUT"));
if (amount_in <= 0n || amount_out_min <= 0n) throw new Error("Use positive amounts");
const ledger = await server.getLatestLedger();
const deadline = ledger.sequence + 12;
const tx = await client.swap_exact_tokens_for_tokens({
  trader: publicKey, token_in: pool.token_a, amount_in, amount_out_min, deadline,
});
console.log("Simulated output", tx.result.unwrap(), "deadline", deadline);
if (process.env.SUBMIT === "yes") {
  const sent = await tx.signAndSend();
  console.log("Confirmed output", sent.result.unwrap());
} else {
  console.log("Simulation only. Set SUBMIT=yes to sign and submit.");
}
