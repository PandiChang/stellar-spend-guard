#![no_std]
// Stellar Spend Guard v2 (2026-12-16 recheck fixes, in repo).
// Fixes found in 30-pass recheck vs v1 (compiled wasm 8.7K, sha256 73119b82…):
//  1. init() could be re-called by anyone -> owner takeover + spent reset.
//  2. record_payment() had no auth -> anyone could exhaust the daily cap (DoS).
//  3. `day` was caller-supplied -> alternating day values reset spentToday,
//     bypassing the daily cap. Day now derives from ledger timestamp.
//  4. spent + amount could overflow i128 -> checked_add.
//  5. check_payment() unwrap() panicked before init -> returns false.
//  6. Allowlist unbounded / duplicates -> capped at 50, deduped.
//  7. README promised set_caps but none existed -> propose_caps/apply_caps
//     with a 24h timelock, so a compromised key cannot raise caps instantly.
//  8. No events / getters / TTL extension -> added.
// Breaking change vs v1: check/record drop the caller-supplied `day` arg.
// Extra v2 hardening: cancel_caps (owner can drop a pending raise) and
// tightening caps (both <= current) apply immediately; only raises wait 24h.
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Vec};

const MAX_ALLOWLIST: u32 = 50;
const CAP_TIMELOCK_SECS: u64 = 86_400;

#[contracttype]
pub enum DataKey {
    Owner,
    Allowlist,
    PerPaymentCap,
    DailyCap,
    SpentToday,
    Day,
    PendingCaps,   // (per_payment_cap, daily_cap)
    CapsEffectiveAt, // ledger timestamp when pending caps may apply
}

#[contract]
pub struct SpendGuard;

fn today(env: &Env) -> u32 {
    (env.ledger().timestamp() / 86_400) as u32
}

fn spent_today(env: &Env) -> i128 {
    let cur_day: u32 = env.storage().instance().get(&DataKey::Day).unwrap_or(0);
    if cur_day == today(env) {
        env.storage().instance().get(&DataKey::SpentToday).unwrap_or(0)
    } else {
        0
    }
}

#[contractimpl]
impl SpendGuard {
    pub fn init(env: Env, owner: Address, per_payment_cap: i128, daily_cap: i128) {
        assert!(
            !env.storage().instance().has(&DataKey::Owner),
            "already initialized"
        );
        owner.require_auth();
        assert!(per_payment_cap > 0 && daily_cap >= per_payment_cap, "invalid caps");
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::PerPaymentCap, &per_payment_cap);
        env.storage().instance().set(&DataKey::DailyCap, &daily_cap);
        env.storage().instance().set(&DataKey::SpentToday, &0i128);
        env.storage().instance().set(&DataKey::Day, &today(&env));
        env.storage().instance().extend_ttl(100_000, 200_000);
        env.events().publish((symbol_short!("init"), owner), (per_payment_cap, daily_cap));
    }

    pub fn set_allowlist(env: Env, allowlist: Vec<Address>) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).expect("not initialized");
        owner.require_auth();
        assert!(allowlist.len() <= MAX_ALLOWLIST, "allowlist too large");
        let mut deduped: Vec<Address> = Vec::new(&env);
        for addr in allowlist.iter() {
            if !deduped.contains(&addr) {
                deduped.push_back(addr);
            }
        }
        env.storage().instance().set(&DataKey::Allowlist, &deduped);
        env.events().publish((symbol_short!("allow"),), deduped.len());
    }

    pub fn propose_caps(env: Env, per_payment_cap: i128, daily_cap: i128) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).expect("not initialized");
        owner.require_auth();
        assert!(per_payment_cap > 0 && daily_cap >= per_payment_cap, "invalid caps");
        env.storage().instance().set(&DataKey::PendingCaps, &(per_payment_cap, daily_cap));
        env.storage().instance().set(
            &DataKey::CapsEffectiveAt,
            &(env.ledger().timestamp() + CAP_TIMELOCK_SECS),
        );
        env.events().publish((symbol_short!("propose"),), (per_payment_cap, daily_cap));
    }

    pub fn apply_caps(env: Env) {
        let effective_at: u64 = env
            .storage()
            .instance()
            .get(&DataKey::CapsEffectiveAt)
            .expect("no pending caps");
        let (per, daily): (i128, i128) = env
            .storage()
            .instance()
            .get(&DataKey::PendingCaps)
            .expect("no pending caps");
        let cur_per: i128 = env.storage().instance().get(&DataKey::PerPaymentCap).unwrap_or(0);
        let cur_daily: i128 = env.storage().instance().get(&DataKey::DailyCap).unwrap_or(0);
        let tightening = per <= cur_per && daily <= cur_daily;
        assert!(
            tightening || env.ledger().timestamp() >= effective_at,
            "timelock not elapsed"
        );
        env.storage().instance().set(&DataKey::PerPaymentCap, &per);
        env.storage().instance().set(&DataKey::DailyCap, &daily);
        env.storage().instance().remove(&DataKey::PendingCaps);
        env.storage().instance().remove(&DataKey::CapsEffectiveAt);
        env.events().publish((symbol_short!("caps"),), (per, daily));
    }

    pub fn cancel_caps(env: Env) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).expect("not initialized");
        owner.require_auth();
        env.storage().instance().remove(&DataKey::PendingCaps);
        env.storage().instance().remove(&DataKey::CapsEffectiveAt);
        env.events().publish((symbol_short!("cancel"),), ());
    }

    // Returns true only if recipient is allowlisted and both caps hold.
    pub fn check_payment(env: Env, to: Address, amount: i128) -> bool {
        if amount <= 0 {
            return false;
        }
        let allow: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::Allowlist)
            .unwrap_or(Vec::new(&env));
        if !allow.contains(&to) {
            return false;
        }
        let per: i128 = match env.storage().instance().get(&DataKey::PerPaymentCap) {
            Some(v) => v,
            None => return false,
        };
        let daily: i128 = match env.storage().instance().get(&DataKey::DailyCap) {
            Some(v) => v,
            None => return false,
        };
        if amount > per {
            return false;
        }
        match spent_today(&env).checked_add(amount) {
            Some(total) => total <= daily,
            None => false,
        }
    }

    pub fn record_payment(env: Env, to: Address, amount: i128) -> bool {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).expect("not initialized");
        owner.require_auth();
        if !Self::check_payment(env.clone(), to.clone(), amount) {
            return false;
        }
        let new_spent = spent_today(&env) + amount; // checked in check_payment
        env.storage().instance().set(&DataKey::Day, &today(&env));
        env.storage().instance().set(&DataKey::SpentToday, &new_spent);
        env.storage().instance().extend_ttl(100_000, 200_000);
        env.events().publish((symbol_short!("record"), to), amount);
        true
    }

    pub fn owner(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Owner)
    }

    pub fn caps(env: Env) -> Option<(i128, i128)> {
        let per: i128 = env.storage().instance().get(&DataKey::PerPaymentCap)?;
        let daily: i128 = env.storage().instance().get(&DataKey::DailyCap)?;
        Some((per, daily))
    }

    pub fn spent(env: Env) -> i128 {
        spent_today(&env)
    }

    pub fn allowlist(env: Env) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&DataKey::Allowlist)
            .unwrap_or(Vec::new(&env))
    }
}

#[cfg(test)]
mod test;
