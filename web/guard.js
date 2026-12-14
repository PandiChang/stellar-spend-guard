// Mirror of contracts/spend-guard rules, dependency-free for the demo/tests.
export function createGuard({ allowlist = [], perPaymentCap, dailyCap }) {
  if (!(perPaymentCap > 0) || !(dailyCap >= perPaymentCap)) throw new Error("invalid caps");
  return { allowlist: new Set(allowlist), perPaymentCap, dailyCap, spentToday: 0, day: null };
}
export function checkPayment(g, { to, amount, day }) {
  if (!Number.isFinite(amount) || amount <= 0) return { ok: false, reason: "amount must be positive" };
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
