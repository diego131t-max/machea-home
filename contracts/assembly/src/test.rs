use super::{AssemblyContract, AssemblyContractClient};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn keeps_the_admin_given_at_deploy() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let id = env.register(AssemblyContract, (admin.clone(),));
    let client = AssemblyContractClient::new(&env, &id);

    assert_eq!(client.admin(), admin);
}
