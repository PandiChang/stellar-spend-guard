#![no_std]
// Soroban skeleton — NOT yet compiled/deployed (no Rust toolchain on build box,
// 2026-12-14). Rules mirror web/guard.js, which is unit-tested.
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
pub enum DataKey { Owner, Allowlist, PerPaymentCap, DailyCap, SpentToday, Day }

#[contract]
pub struct SpendGuard;

#[contractimpl]
impl SpendGuard {
    pub fn init(env: Env, owner: Address, per_payment_cap: i128, daily_cap: i128) {
        owner.require_auth();
        assert!(per_payment_cap > 0 && daily_cap >= per_payment_cap);
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::PerPaymentCap, &per_payment_cap);
        env.storage().instance().set(&DataKey::DailyCap, &daily_cap);
        env.storage().instance().set(&DataKey::SpentToday, &0i128);
    }
    pub fn set_allowlist(env: Env, allowlist: Vec<Address>) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();
        owner.require_auth();
        env.storage().instance().set(&DataKey::Allowlist, &allowlist);
    }
    // Returns true only if recipient is allowlisted and both caps hold.
    pub fn check_payment(env: Env, to: Address, amount: i128, day: u32) -> bool {
        if amount <= 0 { return false; }
        let allow: Vec<Address> = env.storage().instance()
            .get(&DataKey::Allowlist).unwrap_or(Vec::new(&env));
        if !allow.contains(&to) { return false; }
        let per: i128 = env.storage().instance().get(&DataKey::PerPaymentCap).unwrap();
        let daily: i128 = env.storage().instance().get(&DataKey::DailyCap).unwrap();
        let cur_day: u32 = env.storage().instance().get(&DataKey::Day).unwrap_or(0);
        let spent: i128 = if cur_day == day {
            env.storage().instance().get(&DataKey::SpentToday).unwrap_or(0)
        } else { 0 };
        amount <= per && spent + amount <= daily
    }
    pub fn record_payment(env: Env, to: Address, amount: i128, day: u32) -> bool {
        if !Self::check_payment(env.clone(), to, amount, day) { return false; }
        let cur_day: u32 = env.storage().instance().get(&DataKey::Day).unwrap_or(0);
        let spent: i128 = if cur_day == day {
            env.storage().instance().get(&DataKey::SpentToday).unwrap_or(0)
        } else { 0 };
        env.storage().instance().set(&DataKey::Day, &day);
        env.storage().instance().set(&DataKey::SpentToday, &(spent + amount));
        true
    }
}
