#![no_std]

//! # Token Vesting Contract
//!
//! Locks a token allocation for a beneficiary and releases it gradually
//! over a vesting schedule, with an optional cliff period.
//!
//! ## Concepts
//! - **Cliff** — a period before any tokens are released at all
//! - **Vesting Duration** — total time over which all tokens vest
//! - **Vested Amount** — tokens available to claim at any given time
//!
//! ## Flow
//! 1. Funder calls `initialize` with the schedule and deposits tokens
//! 2. Time passes — tokens vest linearly after the cliff
//! 3. Beneficiary calls `claim` to receive all currently vested tokens
//!
//! ## Example
//! 1000 tokens, 6-month cliff, 24-month vesting:
//! - Month 0–6: 0 tokens claimable
//! - Month 6: 250 tokens claimable (cliff release)
//! - Month 12: 500 tokens claimable
//! - Month 24: 1000 tokens claimable (fully vested)

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

mod events;
mod storage;

/// Vesting schedule configuration
#[contracttype]
pub struct VestingConfig {
    pub funder: Address,
    pub beneficiary: Address,
    pub token: Address,
    /// Total tokens to vest
    pub total_amount: i128,
    /// Tokens already claimed by the beneficiary
    pub claimed_amount: i128,
    /// Ledger timestamp when vesting starts
    pub start_timestamp: u64,
    /// Seconds before any tokens are released (cliff)
    pub cliff_seconds: u64,
    /// Total vesting duration in seconds
    pub vesting_seconds: u64,
}

#[contract]
pub struct TokenVestingContract;

#[contractimpl]
impl TokenVestingContract {
    /// Initialize and fund the vesting contract.
    ///
    /// Transfers `total_amount` tokens from the funder into the contract immediately.
    pub fn initialize(
        env: Env,
        funder: Address,
        beneficiary: Address,
        token: Address,
        total_amount: i128,
        cliff_seconds: u64,
        vesting_seconds: u64,
    ) {
        funder.require_auth();

        if storage::is_initialized(&env) {
            panic!("vesting already initialized");
        }

        if total_amount <= 0 {
            panic!("total amount must be greater than zero");
        }

        if vesting_seconds == 0 {
            panic!("vesting duration must be greater than zero");
        }

        if cliff_seconds > vesting_seconds {
            panic!("cliff cannot be longer than vesting duration");
        }

        let start_timestamp = env.ledger().timestamp();

        let config = VestingConfig {
            funder: funder.clone(),
            beneficiary,
            token: token.clone(),
            total_amount,
            claimed_amount: 0,
            start_timestamp,
            cliff_seconds,
            vesting_seconds,
        };

        // Transfer tokens from funder into contract
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&funder, &env.current_contract_address(), &total_amount);

        storage::save_config(&env, &config);
        events::emit_initialized(&env, &funder, total_amount, start_timestamp);
    }

    /// Claim all currently vested tokens.
    ///
    /// Only the beneficiary can call this.
    /// Returns the amount claimed, or panics if nothing is available.
    pub fn claim(env: Env) -> i128 {
        let mut config = storage::load_config(&env);
        config.beneficiary.require_auth();

        let claimable = Self::compute_claimable(&env, &config);

        if claimable == 0 {
            panic!("no tokens available to claim yet");
        }

        let token_client = token::Client::new(&env, &config.token);
        token_client.transfer(
            &env.current_contract_address(),
            &config.beneficiary,
            &claimable,
        );

        config.claimed_amount += claimable;
        storage::save_config(&env, &config);
        events::emit_claimed(&env, &config.beneficiary, claimable);

        claimable
    }

    /// Returns how many tokens are currently claimable by the beneficiary.
    pub fn get_claimable(env: Env) -> i128 {
        let config = storage::load_config(&env);
        Self::compute_claimable(&env, &config)
    }

    /// Returns the full vesting configuration.
    pub fn get_config(env: Env) -> VestingConfig {
        storage::load_config(&env)
    }

    /// Compute how many tokens are currently claimable.
    ///
    /// Linear vesting after the cliff:
    ///   vested = total * (elapsed - cliff) / (duration - cliff)
    fn compute_claimable(env: &Env, config: &VestingConfig) -> i128 {
        let now = env.ledger().timestamp();
        let elapsed = now.saturating_sub(config.start_timestamp);

        // Before cliff — nothing vested
        if elapsed < config.cliff_seconds {
            return 0;
        }

        // After full vesting — everything vested
        let vested = if elapsed >= config.vesting_seconds {
            config.total_amount
        } else {
            // Linear interpolation after cliff
            let vesting_elapsed = elapsed - config.cliff_seconds;
            let vesting_duration = config.vesting_seconds - config.cliff_seconds;
            (config.total_amount * vesting_elapsed as i128) / vesting_duration as i128
        };

        (vested - config.claimed_amount).max(0)
    }
}

#[cfg(test)]
mod test;
