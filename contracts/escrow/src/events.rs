use soroban_sdk::{Address, Env, Symbol, symbol_short};

pub fn emit_initialized(env: &Env, depositor: &Address, amount: i128) {
    env.events().publish(
        (Symbol::new(env, "escrow"), symbol_short!("init")),
        (depositor.clone(), amount),
    );
}

pub fn emit_deposited(env: &Env, depositor: &Address, amount: i128) {
    env.events().publish(
        (Symbol::new(env, "escrow"), symbol_short!("deposit")),
        (depositor.clone(), amount),
    );
}

pub fn emit_released(env: &Env, beneficiary: &Address, amount: i128) {
    env.events().publish(
        (Symbol::new(env, "escrow"), symbol_short!("release")),
        (beneficiary.clone(), amount),
    );
}

pub fn emit_refunded(env: &Env, depositor: &Address, amount: i128) {
    env.events().publish(
        (Symbol::new(env, "escrow"), symbol_short!("refund")),
        (depositor.clone(), amount),
    );
}
