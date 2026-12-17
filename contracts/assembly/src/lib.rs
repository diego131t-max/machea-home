#![no_std]
//! Assembly contract: units, ownership shares (coeficientes), proposals, votes,
//! quorum and majorities under Colombian Law 675 of 2001.
//!
//! Skeleton only. The rules it will enforce are specified in `docs/rules.md`
//! and the planned interface in `docs/architecture.md`.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
}

#[contract]
pub struct AssemblyContract;

#[contractimpl]
impl AssemblyContract {
    /// Runs once, at deploy time.
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Account allowed to configure the complex (units and shares).
    pub fn admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("set by the constructor")
    }
}

#[cfg(test)]
mod test;
