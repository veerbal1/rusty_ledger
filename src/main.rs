// src/main.rs
use rusty_ledger::models::account::Account;
use rusty_ledger::services::wallet::report_balance;

fn main() {
    let mut my_account = Account::new(1, 500);

    let result = my_account.withdraw(100);
    match result {
        Ok(()) => println!(
            "Withdrawal successful! New balance: {}",
            my_account.balance()
        ),
        Err(message) => println!("Transaction failed: {}", message),
    }

    report_balance(&my_account);
}
