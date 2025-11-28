// src/main.rs
use rusty_ledger::models::account::Account;
use rusty_ledger::services::wallet::report_balance;

fn main() {
    let my_account = Account {
        id: 1,
        balance: 5000,
    };

    report_balance(&my_account);
}