use soroban_sdk::{Address, Env, Vec};
use crate::Recipient;

const ADMIN_KEY: &str = "admin";
const TOKEN_KEY: &str = "token";
const RECIPIENTS_KEY: &str = "recipients";

pub fn save_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&ADMIN_KEY, admin);
}

pub fn load_admin(env: &Env) -> Address {
    env.storage().instance().get(&ADMIN_KEY).unwrap_or_else(|| panic!("not initialized"))
}

pub fn save_token(env: &Env, token: &Address) {
    env.storage().instance().set(&TOKEN_KEY, token);
}

pub fn load_token(env: &Env) -> Address {
    env.storage().instance().get(&TOKEN_KEY).unwrap_or_else(|| panic!("not initialized"))
}

pub fn save_recipients(env: &Env, recipients: &Vec<Recipient>) {
    env.storage().instance().set(&RECIPIENTS_KEY, recipients);
}

pub fn load_recipients(env: &Env) -> Vec<Recipient> {
    env.storage().instance().get(&RECIPIENTS_KEY).unwrap_or_else(|| Vec::new(env))
}

pub fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&ADMIN_KEY)
}
