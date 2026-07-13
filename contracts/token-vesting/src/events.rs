use soroban_sdk::{Address, Env, Symbol, symbol_short};

pub fn emit_initialized(env: &Env, funder: &Address, total_amount: i128, start_timestamp: u64) {
    env.events().publish(
        (Symbol::new(env, "vesting"), symbol_short!("init")),
        (funder.clone(), total_amount, start_timestamp),
    );
}

pub fn emit_claimed(env: &Env, beneficiary: &Address, amount: i128) {
    env.events().publish(
        (Symbol::new(env, "vesting"), symbol_short!("claim")),
        (beneficiary.clone(), amount),
    );
}
