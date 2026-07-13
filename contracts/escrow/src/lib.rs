#![no_std]

//! # Escrow Contract
//!
//! Holds funds (XLM or any Stellar asset) in secure on-chain escrow
//! until an arbiter approves or rejects the release.
//!
//! ## Roles
//! - **Depositor** — locks funds into the escrow
//! - **Beneficiary** — receives funds if the arbiter approves
//! - **Arbiter** — trusted third party who approves or rejects release
//!
//! ## Flow
//! 1. Depositor calls `initialize` to set up the escrow parties
//! 2. Depositor calls `deposit` to lock funds
//! 3. Arbiter calls `approve` to release funds to beneficiary
//!    OR arbiter calls `reject` to return funds to depositor

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

mod events;
mod storage;

/// The current status of the escrow
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum EscrowStatus {
    /// Escrow is initialized but no funds deposited yet
    Pending,
    /// Funds have been deposited and are held in escrow
    Active,
    /// Arbiter approved — funds released to beneficiary
    Released,
    /// Arbiter rejected — funds returned to depositor
    Refunded,
}

/// Core escrow configuration stored on-chain
#[contracttype]
pub struct EscrowConfig {
    pub depositor: Address,
    pub beneficiary: Address,
    pub arbiter: Address,
    pub token: Address,
    pub amount: i128,
    pub status: EscrowStatus,
}

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    /// Initialize the escrow with all parties and the token to be held.
    ///
    /// Must be called before any funds are deposited.
    /// Can only be called once — will panic if already initialized.
    pub fn initialize(
        env: Env,
        depositor: Address,
        beneficiary: Address,
        arbiter: Address,
        token: Address,
        amount: i128,
    ) {
        depositor.require_auth();

        if storage::is_initialized(&env) {
            panic!("escrow already initialized");
        }

        if amount <= 0 {
            panic!("amount must be greater than zero");
        }

        let config = EscrowConfig {
            depositor: depositor.clone(),
            beneficiary,
            arbiter,
            token,
            amount,
            status: EscrowStatus::Pending,
        };

        storage::save_config(&env, &config);
        events::emit_initialized(&env, &depositor, amount);
    }

    /// Deposit funds into the escrow.
    ///
    /// Only the depositor can call this. Transfers the agreed amount
    /// from the depositor's account into the contract.
    pub fn deposit(env: Env) {
        let mut config = storage::load_config(&env);

        config.depositor.require_auth();

        if config.status != EscrowStatus::Pending {
            panic!("escrow is not in pending state");
        }

        let token_client = token::Client::new(&env, &config.token);
        token_client.transfer(
            &config.depositor,
            &env.current_contract_address(),
            &config.amount,
        );

        config.status = EscrowStatus::Active;
        storage::save_config(&env, &config);
        events::emit_deposited(&env, &config.depositor, config.amount);
    }

    /// Approve the escrow — releases funds to the beneficiary.
    ///
    /// Only the arbiter can call this.
    pub fn approve(env: Env) {
        let mut config = storage::load_config(&env);

        config.arbiter.require_auth();

        if config.status != EscrowStatus::Active {
            panic!("escrow is not active");
        }

        let token_client = token::Client::new(&env, &config.token);
        token_client.transfer(
            &env.current_contract_address(),
            &config.beneficiary,
            &config.amount,
        );

        config.status = EscrowStatus::Released;
        storage::save_config(&env, &config);
        events::emit_released(&env, &config.beneficiary, config.amount);
    }

    /// Reject the escrow — returns funds to the depositor.
    ///
    /// Only the arbiter can call this.
    pub fn reject(env: Env) {
        let mut config = storage::load_config(&env);

        config.arbiter.require_auth();

        if config.status != EscrowStatus::Active {
            panic!("escrow is not active");
        }

        let token_client = token::Client::new(&env, &config.token);
        token_client.transfer(
            &env.current_contract_address(),
            &config.depositor,
            &config.amount,
        );

        config.status = EscrowStatus::Refunded;
        storage::save_config(&env, &config);
        events::emit_refunded(&env, &config.depositor, config.amount);
    }

    /// Get the current escrow configuration and status.
    pub fn get_config(env: Env) -> EscrowConfig {
        storage::load_config(&env)
    }
}

#[cfg(test)]
mod test;
