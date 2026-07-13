#[cfg(test)]
mod tests {
    use soroban_sdk::{
        testutils::Address as _,
        Address, Env,
        token::{Client as TokenClient, StellarAssetClient},
    };
    use crate::{EscrowContract, EscrowContractClient, EscrowStatus};

    fn setup() -> (Env, Address, Address, Address, Address, EscrowContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();

        let depositor = Address::generate(&env);
        let beneficiary = Address::generate(&env);
        let arbiter = Address::generate(&env);

        // Create a test token and mint to depositor
        let token_admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract(token_admin.clone());
        let token_admin_client = StellarAssetClient::new(&env, &token_id);
        token_admin_client.mint(&depositor, &1000);

        let contract_id = env.register_contract(None, EscrowContract);
        let client = EscrowContractClient::new(&env, &contract_id);

        (env, depositor, beneficiary, arbiter, token_id, client)
    }

    #[test]
    fn test_full_approve_flow() {
        let (_, depositor, beneficiary, arbiter, token_id, client) = setup();

        client.initialize(&depositor, &beneficiary, &arbiter, &token_id, &500);
        client.deposit();
        client.approve();

        let config = client.get_config();
        assert_eq!(config.status, EscrowStatus::Released);
    }

    #[test]
    fn test_full_reject_flow() {
        let (_, depositor, beneficiary, arbiter, token_id, client) = setup();

        client.initialize(&depositor, &beneficiary, &arbiter, &token_id, &500);
        client.deposit();
        client.reject();

        let config = client.get_config();
        assert_eq!(config.status, EscrowStatus::Refunded);
    }

    #[test]
    #[should_panic(expected = "escrow already initialized")]
    fn test_cannot_initialize_twice() {
        let (_, depositor, beneficiary, arbiter, token_id, client) = setup();

        client.initialize(&depositor, &beneficiary, &arbiter, &token_id, &500);
        client.initialize(&depositor, &beneficiary, &arbiter, &token_id, &500);
    }

    #[test]
    #[should_panic(expected = "amount must be greater than zero")]
    fn test_zero_amount_rejected() {
        let (_, depositor, beneficiary, arbiter, token_id, client) = setup();
        client.initialize(&depositor, &beneficiary, &arbiter, &token_id, &0);
    }

    #[test]
    #[should_panic(expected = "escrow is not active")]
    fn test_cannot_approve_before_deposit() {
        let (_, depositor, beneficiary, arbiter, token_id, client) = setup();
        client.initialize(&depositor, &beneficiary, &arbiter, &token_id, &500);
        client.approve();
    }
}
