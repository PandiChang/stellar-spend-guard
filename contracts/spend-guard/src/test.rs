#![cfg(test)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::Vec;

fn setup() -> (Env, SpendGuardClient<'static>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.timestamp = 1_700_000_000);
    let id = env.register_contract(None, SpendGuard);
    let client = SpendGuardClient::new(&env, &id);
    let owner = Address::generate(&env);
    let alice = Address::generate(&env);
    client.init(&owner, &100, &250);
    client.set_allowlist(&Vec::from_array(&env, [alice.clone()]));
    (env, client, owner, alice)
}

#[test]
fn check_and_record_within_caps() {
    let (_env, c, _o, alice) = setup();
    assert!(c.check_payment(&alice, &100));
    assert!(c.record_payment(&alice, &100));
    assert_eq!(c.spent(), 100);
    assert_eq!(c.caps(), Some((100, 250)));
}

#[test]
fn reinit_rejected() {
    let (env, c, _o, _a) = setup();
    let attacker = Address::generate(&env);
    assert!(c.try_init(&attacker, &999_999, &999_999).is_err());
}

#[test]
fn stranger_overcap_and_nonpositive_rejected() {
    let (env, c, _o, alice) = setup();
    let stranger = Address::generate(&env);
    assert!(!c.check_payment(&stranger, &10));
    assert!(!c.check_payment(&alice, &101));
    assert!(!c.check_payment(&alice, &0));
    assert!(!c.check_payment(&alice, &-5));
    assert!(!c.record_payment(&stranger, &10));
    assert_eq!(c.spent(), 0);
}

#[test]
fn daily_cap_and_ledger_day_rollover() {
    let (env, c, _o, alice) = setup();
    assert!(c.record_payment(&alice, &100));
    assert!(c.record_payment(&alice, &100));
    assert!(!c.record_payment(&alice, &100)); // 300 > 250 daily
    assert!(c.record_payment(&alice, &50)); // exactly 250
    env.ledger().with_mut(|l| l.timestamp += 86_400);
    assert_eq!(c.spent(), 0);
    assert!(c.record_payment(&alice, &100));
}

#[test]
fn raise_is_timelocked_tightening_is_immediate() {
    let (env, c, _o, _a) = setup();
    c.propose_caps(&200, &500);
    assert!(c.try_apply_caps().is_err()); // raise must wait 24h
    env.ledger().with_mut(|l| l.timestamp += 86_400);
    c.apply_caps();
    assert_eq!(c.caps(), Some((200, 500)));
    c.propose_caps(&50, &120); // tightening both caps
    c.apply_caps(); // immediate, no wait
    assert_eq!(c.caps(), Some((50, 120)));
}

#[test]
fn cancel_caps_drops_pending_raise() {
    let (env, c, _o, _a) = setup();
    c.propose_caps(&200, &500);
    c.cancel_caps();
    env.ledger().with_mut(|l| l.timestamp += 86_401);
    assert!(c.try_apply_caps().is_err());
    assert_eq!(c.caps(), Some((100, 250)));
}

#[test]
fn allowlist_deduped_and_capped() {
    let (env, c, _o, alice) = setup();
    c.set_allowlist(&Vec::from_array(&env, [alice.clone(), alice.clone()]));
    assert_eq!(c.allowlist().len(), 1);
    let mut big: Vec<Address> = Vec::new(&env);
    for _ in 0..51 {
        big.push_back(Address::generate(&env));
    }
    assert!(c.try_set_allowlist(&big).is_err());
}

#[test]
fn uninitialized_getters_are_safe() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register_contract(None, SpendGuard);
    let c = SpendGuardClient::new(&env, &id);
    let someone = Address::generate(&env);
    assert_eq!(c.owner(), None);
    assert_eq!(c.caps(), None);
    assert_eq!(c.spent(), 0);
    assert!(!c.check_payment(&someone, &10)); // no panic before init
}
