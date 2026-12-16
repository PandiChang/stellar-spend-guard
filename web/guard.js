// Mirror of contracts/spend-guard rules (v2), dependency-free for demo/tests.
// The contract derives the day from ledger time; here `day`/`now` are explicit
// simulated-clock inputs so tests/demo can show rollover and the timelock.
export const MAX_ALLOWLIST = 50;
export const CAP_TIMELOCK_SECS = 86400;

export function createGuard({ allowlist = [], perPaymentCap, dailyCap }) {
  if (!Number.isSafeInteger(perPaymentCap) || !Number.isSafeInteger(dailyCap) ||
      !(perPaymentCap > 0) || !(dailyCap >= perPaymentCap)) throw new Error("invalid caps");
  const set = new Set(allowlist);
  if (set.size > MAX_ALLOWLIST) throw new Error("allowlist too large");
  return { allowlist: set, perPaymentCap, dailyCap, spentToday: 0, day: null,
           pendingCaps: null, capsEffectiveAt: null };
}
export function checkPayment(g, { to, amount, day }) {
  if (!Number.isSafeInteger(amount) || amount <= 0) return { ok: false, reason: "amount must be a positive integer" };
  if (!g.allowlist.has(to)) return { ok: false, reason: "recipient not allowlisted" };
  if (amount > g.perPaymentCap) return { ok: false, reason: "over per-payment cap" };
  const spent = g.day === day ? g.spentToday : 0;
  if (spent + amount > g.dailyCap) return { ok: false, reason: "over daily cap" };
  return { ok: true };
}
export function recordPayment(g, p) {
  const r = checkPayment(g, p);
  if (!r.ok) return r;
  if (g.day !== p.day) { g.day = p.day; g.spentToday = 0; }
  g.spentToday += p.amount;
  return { ok: true, spentToday: g.spentToday };
}
export function proposeCaps(g, { perPaymentCap, dailyCap, now }) {
  if (!Number.isSafeInteger(perPaymentCap) || !Number.isSafeInteger(dailyCap) ||
      !(perPaymentCap > 0) || !(dailyCap >= perPaymentCap)) return { ok: false, reason: "invalid caps" };
  g.pendingCaps = { perPaymentCap, dailyCap };
  g.capsEffectiveAt = now + CAP_TIMELOCK_SECS;
  return { ok: true, effectiveAt: g.capsEffectiveAt };
}
export function applyCaps(g, { now }) {
  if (!g.pendingCaps) return { ok: false, reason: "no pending caps" };
  const { perPaymentCap, dailyCap } = g.pendingCaps;
  const tightening = perPaymentCap <= g.perPaymentCap && dailyCap <= g.dailyCap;
  if (!tightening && now < g.capsEffectiveAt) return { ok: false, reason: "timelock not elapsed" };
  g.perPaymentCap = perPaymentCap; g.dailyCap = dailyCap;
  g.pendingCaps = null; g.capsEffectiveAt = null;
  return { ok: true };
}
export function cancelCaps(g) {
  g.pendingCaps = null; g.capsEffectiveAt = null;
  return { ok: true };
}
