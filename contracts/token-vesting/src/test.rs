#[cfg(test)]
mod tests {
    use soroban_sdk::{
        testutils::{Address as _, Ledger},
        Address, Env,
        token::{Client as TokenClient, StellarAssetClient},
    };
    use crate::{TokenVestingContract, TokenVestingContractClient};

    const TOTAL: i128 = 1000;
    const CLIFF: u64 = 100;   // 100 seconds cliff
    const DURATION: u64 = 400; // 400 seconds total vesting

    fn setup() -> (Env, Address, Address, Address, TokenVestingContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().with_mut(|l| l.timestamp = 0);

        let funder = Address::generate(&env);
        let beneficiary = Address::generate(&env);

        let token_admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract(token_admin.clone());
        StellarAssetClient::new(&env, &token_id).mint(&funder, &TOTAL);

        let contract_id = env.register_contract(None, TokenVestingContract);
        let client = TokenVestingContractClient::new(&env, &contract_id);

        client.initialize(&funder, &beneficiary, &token_id, &TOTAL, &CLIFF, &DURATION);

        (env, funder, beneficiary, token_id, client)
    }

    #[test]
    fn test_nothing_claimable_before_cliff() {
        let (env, _, _, _, client) = setup();
        env.ledger().with_mut(|l| l.timestamp = 50); // before cliff
        assert_eq!(client.get_claimable(), 0);
    }

    #[test]
    fn test_partial_vesting_after_cliff() {
        let (env, _, _, _, client) = setup();
        // At timestamp 200: 100 seconds into vesting after cliff (100s cliff, 300s remaining)
        env.ledger().with_mut(|l| l.timestamp = 200);
        let claimable = client.get_claimable();
        assert!(claimable > 0 && claimable < TOTAL);
    }

    #[test]
    fn test_fully_vested_after_duration() {
        let (env, _, _, _, client) = setup();
        env.ledger().with_mut(|l| l.timestamp = DURATION + 1);
        assert_eq!(client.get_claimable(), TOTAL);
    }

    #[test]
    fn test_claim_reduces_claimable() {
        let (env, _, _, _, client) = setup();
        env.ledger().with_mut(|l| l.timestamp = DURATION + 1);
        client.claim();
        assert_eq!(client.get_claimable(), 0);
    }

    #[test]
    #[should_panic(expected = "no tokens available to claim yet")]
    fn test_cannot_claim_before_cliff() {
        let (env, _, _, _, client) = setup();
        env.ledger().with_mut(|l| l.timestamp = 50);
        client.claim();
    }

    #[test]
    #[should_panic(expected = "cliff cannot be longer than vesting duration")]
    fn test_cliff_longer_than_duration_rejected() {
        let env = Env::default();
        env.mock_all_auths();
        let funder = Address::generate(&env);
        let beneficiary = Address::generate(&env);
        let token_admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract(token_admin.clone());
        StellarAssetClient::new(&env, &token_id).mint(&funder, &1000);
        let contract_id = env.register_contract(None, TokenVestingContract);
        let client = TokenVestingContractClient::new(&env, &contract_id);
        client.initialize(&funder, &beneficiary, &token_id, &1000, &500, &100);
    }
}
