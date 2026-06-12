#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, Symbol, symbol_short,
};

#[contract]
pub struct TipJarContract;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    CreatorTotal(Address),
}

#[contractimpl]
impl TipJarContract {

    // Gửi tip cho creator
    pub fn send_tip(
        env: Env,
        from: Address,
        creator: Address,
        amount: i128,
    ) {
        from.require_auth();

        if amount <= 0 {
            panic!("Amount must be greater than 0");
        }

        // Lấy tổng tip hiện tại
        let key = DataKey::CreatorTotal(creator.clone());

        let current_total: i128 = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(0);

        let new_total = current_total + amount;

        env.storage()
            .persistent()
            .set(&key, &new_total);

        // Event log
        env.events().publish(
            (symbol_short!("TIP"),),
            (from, creator, amount),
        );
    }

    // Xem tổng tip của creator
    pub fn get_total_tips(
        env: Env,
        creator: Address,
    ) -> i128 {
        let key = DataKey::CreatorTotal(creator);

        env.storage()
            .persistent()
            .get(&key)
            .unwrap_or(0)
    }
}