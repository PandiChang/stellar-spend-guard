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

import { proposeCaps, applyCaps, cancelCaps } from "../web/guard.js";
test("fractional / unsafe amounts rejected (stroops are integers)", () => {
  assert.equal(checkPayment(g(), { to: "GABC", amount: 1.5, day: 1 }).ok, false);
  assert.equal(checkPayment(g(), { to: "GABC", amount: 2 ** 60, day: 1 }).ok, false);
});
test("allowlist deduped and capped at 50", () => {
  const x = createGuard({ allowlist: ["A", "A"], perPaymentCap: 1, dailyCap: 1 });
  assert.equal(x.allowlist.size, 1);
  assert.throws(() => createGuard({ allowlist: Array.from({length:51},(_,i)=>"G"+i), perPaymentCap: 1, dailyCap: 1 }));
});
test("cap raise timelocked 24h, tightening immediate, cancel drops pending", () => {
  const x = g();
  assert.equal(proposeCaps(x, { perPaymentCap: 200, dailyCap: 500, now: 1000 }).ok, true);
  assert.equal(applyCaps(x, { now: 1000 }).ok, false);
  assert.equal(applyCaps(x, { now: 1000 + 86400 }).ok, true);
  assert.equal(x.perPaymentCap, 200);
  proposeCaps(x, { perPaymentCap: 50, dailyCap: 120, now: 2000 });
  assert.equal(applyCaps(x, { now: 2000 }).ok, true);
  proposeCaps(x, { perPaymentCap: 999, dailyCap: 999, now: 3000 });
  cancelCaps(x);
  assert.equal(applyCaps(x, { now: 3000 + 90000 }).ok, false);
  assert.equal(x.perPaymentCap, 50);
});
