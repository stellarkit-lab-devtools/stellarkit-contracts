use soroban_sdk::Env;
use crate::EscrowConfig;

const CONFIG_KEY: &str = "config";

pub fn save_config(env: &Env, config: &EscrowConfig) {
    env.storage().instance().set(&CONFIG_KEY, config);
}

pub fn load_config(env: &Env) -> EscrowConfig {
    env.storage()
        .instance()
        .get(&CONFIG_KEY)
        .unwrap_or_else(|| panic!("escrow not initialized"))
}

pub fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&CONFIG_KEY)
}
