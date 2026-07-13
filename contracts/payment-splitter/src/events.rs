use soroban_sdk::{Address, Env, Symbol, symbol_short};

pub fn emit_initialized(env: &Env, admin: &Address) {
    env.events().publish(
        (Symbol::new(env, "splitter"), symbol_short!("init")),
        admin.clone(),
    );
}

pub fn emit_recipient_added(env: &Env, address: &Address, share_bps: u32) {
    env.events().publish(
        (Symbol::new(env, "splitter"), symbol_short!("add")),
        (address.clone(), share_bps),
    );
}

pub fn emit_split(env: &Env, sender: &Address, amount: i128) {
    env.events().publish(
        (Symbol::new(env, "splitter"), symbol_short!("split")),
        (sender.clone(), amount),
    );
}
