// src/models/account.rs

pub struct Account {
    id: u64,
    balance: u64,
}

impl Account {
    pub fn new(id: u64, balance: u64) -> Self {
        Self { id, balance }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }

    pub fn deposit(&mut self, amount: u64) {
        self.balance += amount
    }

    pub fn withdraw(&mut self, amount: u64) -> Result<(), String> {
        if self.balance < amount {
            println!("Not enough money!");
            return Err("Not enough money".to_string());
        }

        self.balance -= amount;
        println!("Withdraw successful!");
        Ok(())
    }
}

// src/models/account.rs (at the bottom)

#[cfg(test)]
mod tests {
    use super::*; // Import everything from the parent file (Account)

    #[test]
    fn test_deposit_works() {
        // 1. Setup
        let mut acc = Account::new(1, 100);

        // 2. Action
        acc.deposit(50);

        // 3. Verification (The Assert)
        assert_eq!(acc.balance(), 150);
    }

    #[test]
    fn test_withdraw_fails_if_poor() {
        let mut acc = Account::new(2, 200);

        let result = acc.withdraw(500);

        assert!(result.is_err());
    }
}
