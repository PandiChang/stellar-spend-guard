import { test } from "node:test";
import assert from "node:assert";
import { createGuard, checkPayment, recordPayment } from "../web/guard.js";
const g = () => createGuard({ allowlist: ["GABC"], perPaymentCap: 100, dailyCap: 250 });
test("allowlisted within caps passes, equality allowed", () => {
  assert.equal(checkPayment(g(), { to: "GABC", amount: 100, day: 1 }).ok, true);
});
test("non-allowlisted / over cap / non-positive rejected", () => {
  assert.equal(checkPayment(g(), { to: "GXYZ", amount: 1, day: 1 }).ok, false);
  assert.equal(checkPayment(g(), { to: "GABC", amount: 101, day: 1 }).ok, false);
  assert.equal(checkPayment(g(), { to: "GABC", amount: 0, day: 1 }).ok, false);
  assert.equal(checkPayment(g(), { to: "GABC", amount: -5, day: 1 }).ok, false);
});
test("daily cap accumulates and rolls over next day", () => {
  const x = g();
  assert.equal(recordPayment(x, { to: "GABC", amount: 100, day: 1 }).ok, true);
  assert.equal(recordPayment(x, { to: "GABC", amount: 100, day: 1 }).ok, true);
  assert.equal(recordPayment(x, { to: "GABC", amount: 100, day: 1 }).ok, false);
  assert.equal(recordPayment(x, { to: "GABC", amount: 100, day: 2 }).ok, true);
});
