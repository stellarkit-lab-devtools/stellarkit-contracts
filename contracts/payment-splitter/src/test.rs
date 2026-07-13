#[cfg(test)]
mod tests {
    use soroban_sdk::{
        testutils::Address as _,
        Address, Env,
        token::{Client as TokenClient, StellarAssetClient},
    };
    use crate::{PaymentSplitterContract, PaymentSplitterContractClient};

    fn setup() -> (Env, Address, Address, Address, PaymentSplitterContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let sender = Address::generate(&env);

        let token_admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract(token_admin.clone());
        let token_admin_client = StellarAssetClient::new(&env, &token_id);
        token_admin_client.mint(&sender, &10000);

        let contract_id = env.register_contract(None, PaymentSplitterContract);
        let client = PaymentSplitterContractClient::new(&env, &contract_id);

        client.initialize(&admin, &token_id);

        (env, admin, sender, token_id, client)
    }

    #[test]
    fn test_split_between_two_recipients() {
        let (env, admin, sender, token_id, client) = setup();

        let recipient_a = Address::generate(&env);
        let recipient_b = Address::generate(&env);

        client.add_recipient(&recipient_a, &6000); // 60%
        client.add_recipient(&recipient_b, &4000); // 40%

        client.split(&sender, &1000);

        let token = TokenClient::new(&env, &token_id);
        assert_eq!(token.balance(&recipient_a), 600);
        assert_eq!(token.balance(&recipient_b), 400);
    }

    #[test]
    #[should_panic(expected = "total shares must equal 10000")]
    fn test_cannot_split_with_incomplete_shares() {
        let (env, _, sender, _, client) = setup();
        let recipient = Address::generate(&env);
        client.add_recipient(&recipient, &5000); // only 50%
        client.split(&sender, &1000);
    }

    #[test]
    #[should_panic(expected = "total shares would exceed 10000")]
    fn test_cannot_exceed_total_shares() {
        let (env, _, _, _, client) = setup();
        let recipient_a = Address::generate(&env);
        let recipient_b = Address::generate(&env);
        client.add_recipient(&recipient_a, &6000);
        client.add_recipient(&recipient_b, &5000); // would exceed 10000
    }

    #[test]
    fn test_get_total_shares() {
        let (env, _, _, _, client) = setup();
        let recipient = Address::generate(&env);
        client.add_recipient(&recipient, &7500);
        assert_eq!(client.get_total_shares(), 7500);
    }
}
