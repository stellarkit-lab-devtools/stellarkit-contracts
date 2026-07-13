#![no_std]

//! # Payment Splitter Contract
//!
//! Accepts incoming token payments and automatically splits them
//! across registered recipients according to pre-defined percentage shares.
//!
//! ## Use Cases
//! - Revenue sharing between team members
//! - Royalty distribution for creators
//! - Automated treasury allocation
//!
//! ## Rules
//! - Shares are defined in basis points (1 share = 0.01%)
//! - Total shares across all recipients must equal 10000 (100%)
//! - Only the admin can add or remove recipients
//! - Anyone can trigger a split payment

use soroban_sdk::{
    contract, contractimpl, contracttype,
    token, Address, Env, Vec,
};

mod events;
mod storage;

/// A registered payment recipient with their share
#[contracttype]
#[derive(Clone)]
pub struct Recipient {
    pub address: Address,
    /// Share in basis points — 10000 = 100%, 5000 = 50%, 100 = 1%
    pub share_bps: u32,
}

#[contract]
pub struct PaymentSplitterContract;

#[contractimpl]
impl PaymentSplitterContract {
    /// Initialize the splitter with an admin and token address.
    ///
    /// The admin is the only address that can add/remove recipients.
    pub fn initialize(env: Env, admin: Address, token: Address) {
        admin.require_auth();

        if storage::is_initialized(&env) {
            panic!("splitter already initialized");
        }

        storage::save_admin(&env, &admin);
        storage::save_token(&env, &token);
        storage::save_recipients(&env, &Vec::new(&env));

        events::emit_initialized(&env, &admin);
    }

    /// Add a recipient with a share in basis points.
    ///
    /// Total shares across all recipients must not exceed 10000.
    /// Only the admin can call this.
    pub fn add_recipient(env: Env, address: Address, share_bps: u32) {
        let admin = storage::load_admin(&env);
        admin.require_auth();

        if share_bps == 0 {
            panic!("share must be greater than zero");
        }

        let mut recipients = storage::load_recipients(&env);
        let current_total: u32 = recipients.iter().map(|r| r.share_bps).sum();

        if current_total + share_bps > 10000 {
            panic!("total shares would exceed 10000 basis points (100%)");
        }

        recipients.push_back(Recipient { address: address.clone(), share_bps });
        storage::save_recipients(&env, &recipients);

        events::emit_recipient_added(&env, &address, share_bps);
    }

    /// Split an incoming payment across all registered recipients.
    ///
    /// Caller sends `amount` tokens to the contract, which immediately
    /// distributes them proportionally to each recipient.
    /// Total shares must equal exactly 10000 before splitting.
    pub fn split(env: Env, sender: Address, amount: i128) {
        sender.require_auth();

        if amount <= 0 {
            panic!("amount must be greater than zero");
        }

        let recipients = storage::load_recipients(&env);
        let total_shares: u32 = recipients.iter().map(|r| r.share_bps).sum();

        if total_shares != 10000 {
            panic!("total shares must equal 10000 basis points before splitting");
        }

        let token_id = storage::load_token(&env);
        let token_client = token::Client::new(&env, &token_id);

        // Transfer full amount into contract first
        token_client.transfer(&sender, &env.current_contract_address(), &amount);

        // Distribute to each recipient proportionally
        for recipient in recipients.iter() {
            let payout = (amount * recipient.share_bps as i128) / 10000;
            if payout > 0 {
                token_client.transfer(
                    &env.current_contract_address(),
                    &recipient.address,
                    &payout,
                );
            }
        }

        events::emit_split(&env, &sender, amount);
    }

    /// Get all registered recipients and their shares.
    pub fn get_recipients(env: Env) -> Vec<Recipient> {
        storage::load_recipients(&env)
    }

    /// Get the total allocated shares in basis points.
    pub fn get_total_shares(env: Env) -> u32 {
        let recipients = storage::load_recipients(&env);
        recipients.iter().map(|r| r.share_bps).sum()
    }
}

#[cfg(test)]
mod test;
