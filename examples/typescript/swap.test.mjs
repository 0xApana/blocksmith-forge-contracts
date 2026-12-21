import assert from "node:assert/strict";
import { mock, test } from "node:test";
import { Keypair, Networks, rpc } from "@stellar/stellar-sdk";

test("uses token A and a ledger deadline, and submits only on opt-in", async () => {
  const trader = Keypair.random();
  const original = process.env;
  process.env = { ...original, NETWORK: "testnet", TRADER_SECRET: trader.secret(),
    POOL_ID: "fixture", AMOUNT_IN: "10000", MIN_OUT: "9800", SUBMIT: "no" };
  mock.method(rpc.Server.prototype, "getNetwork", async () => ({ passphrase: Networks.TESTNET }));
  mock.method(rpc.Server.prototype, "getLatestLedger", async () => ({ sequence: 100 }));
  const submit = mock.fn(async () => ({ result: { unwrap: () => 9871n } }));
  class Client {
    async get_pool_info() {
      return { result: { unwrap: () => ({ token_a: "A" }) } };
    }
    async swap_exact_tokens_for_tokens(args) {
      assert.deepEqual(args, { trader: trader.publicKey(), token_in: "A",
        amount_in: 10000n, amount_out_min: 9800n, deadline: 112 });
      return { result: { unwrap: () => 9871n }, signAndSend: submit };
    }
  }
  mock.module("./bindings/dist/index.js", { namedExports: { Client } });
  try {
    await import("./swap.ts?preview");
    assert.equal(submit.mock.callCount(), 0);
    process.env.SUBMIT = "yes";
    await import("./swap.ts?submit");
    assert.equal(submit.mock.callCount(), 1);
    process.env.NETWORK = "mainnet";
    await assert.rejects(import("./swap.ts?mainnet"), /Testnet only/);
  } finally {
    process.env = original;
    mock.restoreAll();
  }
});
