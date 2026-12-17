use super::{BudgetContract, BudgetContractClient};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn keeps_the_admin_and_assembly_given_at_deploy() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let assembly = Address::generate(&env);

    let id = env.register(BudgetContract, (admin.clone(), assembly.clone()));
    let client = BudgetContractClient::new(&env, &id);

    assert_eq!(client.admin(), admin);
    assert_eq!(client.assembly(), assembly);
}
