#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    symbol_short, Address, Env, String, Symbol,
};

#[contracttype]
#[derive(Clone)]
pub struct Property {
    pub id: u64,
    pub owner: Address,
    pub title: String,
    pub location: String,
    pub price: i128,
    pub sold: bool,
}

#[contracttype]
pub enum PropertyKey {
    Property(u64),
    Counter,
}

#[contract]
pub struct RealEstateContract;

#[contractimpl]
impl RealEstateContract {

    // Tạo bất động sản mới
    pub fn create_property(
        env: Env,
        owner: Address,
        title: String,
        location: String,
        price: i128,
    ) -> u64 {

        owner.require_auth();

        let mut counter: u64 = env
            .storage()
            .persistent()
            .get(&PropertyKey::Counter)
            .unwrap_or(0);

        counter += 1;

        let property = Property {
            id: counter,
            owner,
            title,
            location,
            price,
            sold: false,
        };

        env.storage()
            .persistent()
            .set(&PropertyKey::Property(counter), &property);

        env.storage()
            .persistent()
            .set(&PropertyKey::Counter, &counter);

        counter
    }

    // Xem thông tin bất động sản
    pub fn get_property(
        env: Env,
        id: u64,
    ) -> Property {

        env.storage()
            .persistent()
            .get(&PropertyKey::Property(id))
            .unwrap()
    }

    // Mua bất động sản
    pub fn buy_property(
        env: Env,
        buyer: Address,
        id: u64,
    ) {

        buyer.require_auth();

        let mut property: Property = env
            .storage()
            .persistent()
            .get(&PropertyKey::Property(id))
            .unwrap();

        if property.sold {
            panic!("Property already sold");
        }

        property.owner = buyer;
        property.sold = true;

        env.storage()
            .persistent()
            .set(&PropertyKey::Property(id), &property);
    }

    // Cập nhật giá
    pub fn update_price(
        env: Env,
        owner: Address,
        id: u64,
        new_price: i128,
    ) {

        owner.require_auth();

        let mut property: Property = env
            .storage()
            .persistent()
            .get(&PropertyKey::Property(id))
            .unwrap();

        if property.owner != owner {
            panic!("Not owner");
        }

        property.price = new_price;

        env.storage()
            .persistent()
            .set(&PropertyKey::Property(id), &property);
    }
}