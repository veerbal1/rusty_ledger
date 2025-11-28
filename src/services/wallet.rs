// src/services/wallet.rs

// 1. We have to import the Account struct
use crate::models::account::Account;

// 2. A function that reads the account
pub fn report_balance(acc: &Account) {
    println!("Account ID: {}, Balance: {}", acc.id(), acc.balance());
}
