use soroban_sdk::Env;
use crate::VestingConfig;

const CONFIG_KEY: &str = "config";

pub fn save_config(env: &Env, config: &VestingConfig) {
    env.storage().instance().set(&CONFIG_KEY, config);
}

pub fn load_config(env: &Env) -> VestingConfig {
    env.storage()
        .instance()
        .get(&CONFIG_KEY)
        .unwrap_or_else(|| panic!("vesting not initialized"))
}

pub fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&CONFIG_KEY)
}
