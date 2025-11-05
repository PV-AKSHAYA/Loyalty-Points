#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, Address, symbol_short};

// Structure to store customer loyalty data
#[contracttype]
#[derive(Clone)]
pub struct Customer {
    pub address: Address,
    pub points: u64,
    pub total_earned: u64,
    pub total_redeemed: u64,
}

// Mapping customer address to their loyalty data
#[contracttype]
pub enum CustomerBook {
    Customer(Address)
}

// Symbol for tracking total system points
const TOTAL_POINTS: Symbol = symbol_short!("TOTAL_PTS");

#[contract]
pub struct LoyaltyPointsContract;

#[contractimpl]
impl LoyaltyPointsContract {
    
    // Function to award points to a customer (called by merchant/admin)
    pub fn award_points(env: Env, customer_addr: Address, points: u64) {
        // Get or create customer record
        let mut customer = Self::get_customer(env.clone(), customer_addr.clone());
        
        // Update customer points
        customer.address = customer_addr.clone();
        customer.points += points;
        customer.total_earned += points;
        
        // Update total system points
        let mut total: u64 = env.storage().instance().get(&TOTAL_POINTS).unwrap_or(0);
        total += points;
        
        // Store updated data
        env.storage().instance().set(&CustomerBook::Customer(customer_addr.clone()), &customer);
        env.storage().instance().set(&TOTAL_POINTS, &total);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Awarded {} points to customer", points);
    }
    
    // Function to redeem points (called by customer)
    pub fn redeem_points(env: Env, customer_addr: Address, points: u64) {
        // Get customer record
        let mut customer = Self::get_customer(env.clone(), customer_addr.clone());
        
        // Check if customer has enough points
        if customer.points >= points {
            customer.points -= points;
            customer.total_redeemed += points;
            
            // Store updated customer data
            env.storage().instance().set(&CustomerBook::Customer(customer_addr.clone()), &customer);
            env.storage().instance().extend_ttl(5000, 5000);
            
            log!(&env, "Customer redeemed {} points", points);
        } else {
            log!(&env, "Insufficient points for redemption");
            panic!("Insufficient points!");
        }
    }
    
    // Function to check customer balance
    pub fn get_customer(env: Env, customer_addr: Address) -> Customer {
        let key = CustomerBook::Customer(customer_addr.clone());
        
        env.storage().instance().get(&key).unwrap_or(Customer {
            address: customer_addr,
            points: 0,
            total_earned: 0,
            total_redeemed: 0,
        })
    }
    
    // Function to view total system points distributed
    pub fn get_total_points(env: Env) -> u64 {
        env.storage().instance().get(&TOTAL_POINTS).unwrap_or(0)
    }
}