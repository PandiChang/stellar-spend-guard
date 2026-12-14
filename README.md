# Stellar Spend Guard

DeFi & Savings entry for Rise In x Stellar "Build Your Bridge" hackathon
(https://www.risein.com/programs/build-your-bridge-hackathon, submission due 2026-12-20).

A savings-side spending guard on Soroban: before a payment leaves a savings
vault, three checks must pass — recipient allowlist, per-payment cap, and a
rolling daily cap. Anything else is rejected on-chain, so a mistaken or
oversized transfer cannot drain savings.

## Status (2026-12-15)
- Soroban contract source (`contracts/spend-guard`), JS mirror of the
  guard logic with unit tests (`web/guard.js`, `test/`), demo page (`web/`).
- Contract compiles: `cargo build --target wasm32v1-none --release` succeeds
  (spend_guard.wasm, 8.7K); JS mirror unit tests pass 3/3.
- Not yet: deployed to Stellar testnet (CLI deploy connection issue, being
  worked on), wallet connect in demo. Those are the next steps before
  the 2026-12-19 internal deadline; this repo does not claim a live deployment.

## Run the logic tests
```bash
node --test test/guard.test.mjs
```

## Open the demo
Open `web/index.html` in a browser; it exercises the same guard rules locally.

## Layout
- `contracts/spend-guard/` — Soroban (Rust) contract: `init`, `set_allowlist`,
  `set_caps`, `check_payment`, `record_payment`.
- `web/guard.js` — dependency-free mirror of the contract rules for the demo.
- `test/guard.test.mjs` — edge cases: allowlist miss, cap equality, daily
  window rollover, zero/negative amounts.
