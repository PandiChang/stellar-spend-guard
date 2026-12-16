# Stellar Spend Guard

DeFi & Savings entry for Rise In x Stellar "Build Your Bridge" hackathon
(https://www.risein.com/programs/build-your-bridge-hackathon, submission due 2026-12-20).

A savings-side spending guard on Soroban. Most savings losses are not hacks —
they are a wrong recipient, an extra zero, or an impulsive oversized transfer.
Spend Guard puts three checks on-chain before a payment is recorded:
recipient allowlist, per-payment cap, and a daily cap whose day is derived
from ledger time (it cannot be spoofed by the caller). Raising the caps is
timelocked for 24 hours, so a compromised key cannot lift the limits
instantly; tightening them applies immediately, and a pending raise can be
cancelled by the owner.

**Honest scope:** this version is a policy guard + recording layer. It does
not custody or move tokens yet. Next step: wire `record_payment` to a token
transfer from a vault account so enforcement and settlement are atomic.

## Status (2026-12-16)
- Contract v2 in repo (`contracts/spend-guard`): re-init guard, owner auth on
  record/allowlist/caps, ledger-derived day, checked arithmetic, allowlist
  cap 50 + dedupe, events, getters, TTL extension.
- JS mirror of the rules with unit tests (`web/guard.js`, `test/`), and an
  interactive browser demo with attack scenarios (`web/index.html`, simulated
  clock, clearly labelled — no live contract ID is claimed there).
- Not yet: testnet deployment + Contract ID (deployment pending; will be
  filled in here with explorer links once live), wallet connect in demo,
  repo linked to Stellar Passport.

## Contract interface
`init(owner, per_payment_cap, daily_cap)` (once only) ·
`set_allowlist(addresses)` · `propose_caps(per, daily)` / `apply_caps()` /
`cancel_caps()` · `check_payment(to, amount) -> bool` ·
`record_payment(to, amount) -> bool` · getters `owner()` / `caps()` /
`spent()` / `allowlist()`. Amounts are i128 stroops.

## Run the tests
```bash
node --test test/guard.test.mjs          # JS mirror: 6 tests
cd contracts/spend-guard && cargo test   # Soroban contract: 8 tests
```

## Open the demo
Open `web/index.html` in a browser; create a guard, try payments, and run the
attack scenarios (stranger recipient, over-cap, zero/negative/fractional).

## Layout
- `contracts/spend-guard/` — Soroban (Rust, soroban-sdk 22) contract + tests.
- `web/guard.js` — dependency-free mirror of the contract rules.
- `web/index.html` — interactive demo (local rules, simulated clock).
- `test/guard.test.mjs` — JS edge cases incl. timelock/tightening/cancel.
