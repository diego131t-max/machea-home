#![no_std]
//! Budget contract: approved budget by category with spending caps, a
//! contingency fund, and milestone payments that need two approvals.
//!
//! A spend that needs an assembly decision is checked against the assembly
//! contract whose address is stored here. Skeleton only: see
//! `docs/architecture.md` for the planned interface.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Assembly,
}

#[contract]
pub struct BudgetContract;

#[contractimpl]
impl BudgetContract {
    /// Runs once, at deploy time. `assembly` is the deployed assembly contract.
    pub fn __constructor(env: Env, admin: Address, assembly: Address) {
        let storage = env.storage().instance();
        storage.set(&DataKey::Admin, &admin);
        storage.set(&DataKey::Assembly, &assembly);
    }

    /// Account allowed to configure the budget.
    pub fn admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("set by the constructor")
    }

    /// Assembly contract consulted for approvals.
    pub fn assembly(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Assembly)
            .expect("set by the constructor")
    }
}

#[cfg(test)]
mod test;
