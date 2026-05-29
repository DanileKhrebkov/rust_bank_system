use crate::Storage;

#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    InsufficientFunds,
    InvalidAccount,
}

pub trait Transaction {
    fn apply(&self, storage: &mut Storage) -> Result<(), TxError>;
}

pub struct Deposit {
    pub account: String,
    pub amount: i64,
}

impl Transaction for Deposit {
    fn apply(&self, storage: &mut Storage) -> Result<(), TxError> {
        if self.amount <= 0 {
            return Err(TxError::InvalidAccount);
        }
        
        if let Some(balance) = storage.accounts.get_mut(&self.account) {
            balance.amount += self.amount;
            Ok(())
        } else {
            Err(TxError::InvalidAccount)
        }
    }
}

pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: i64,
}

impl Transaction for Transfer {
    fn apply(&self, storage: &mut Storage) -> Result<(), TxError> {
        if self.amount <= 0 {
            return Err(TxError::InvalidAccount);
        }
        
        let from_balance = match storage.accounts.get_mut(&self.from) {
            Some(balance) => balance,
            None => return Err(TxError::InvalidAccount),
        };
        
        if from_balance.amount < self.amount {
            return Err(TxError::InsufficientFunds);
        }
        
        from_balance.amount -= self.amount;
        
        let to_balance = match storage.accounts.get_mut(&self.to) {
            Some(balance) => balance,
            None => return Err(TxError::InvalidAccount),
        };
        
        to_balance.amount += self.amount;
        
        Ok(())
    }
}

pub struct Withdraw {
    pub account: String,
    pub amount: i64,
}

impl Transaction for Withdraw {
    fn apply(&self, storage: &mut Storage) -> Result<(), TxError> {
        if self.amount <= 0 {
            return Err(TxError::InvalidAccount);
        }
        
        if let Some(balance) = storage.accounts.get_mut(&self.account) {
            if balance.amount >= self.amount {
                balance.amount -= self.amount;
                Ok(())
            } else {
                Err(TxError::InsufficientFunds)
            }
        } else {
            Err(TxError::InvalidAccount)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Balance;

    fn create_test_storage() -> Storage {
        let mut storage = Storage::new();
        let mut alice_balance = Balance::new();
        alice_balance.amount = 1000;
        let mut bob_balance = Balance::new();
        bob_balance.amount = 500;
        
        storage.accounts.insert("Alice".to_string(), alice_balance);
        storage.accounts.insert("Bob".to_string(), bob_balance);
        storage
    }

    #[test]
    fn test_deposit_transaction() {
        let mut storage = create_test_storage();
        let deposit = Deposit {
            account: "Alice".to_string(),
            amount: 200,
        };
        
        assert!(deposit.apply(&mut storage).is_ok());
        assert_eq!(storage.get_balance(&"Alice".to_string()).unwrap(), 1200);
    }

    #[test]
    fn test_deposit_to_nonexistent_account() {
        let mut storage = create_test_storage();
        let deposit = Deposit {
            account: "Charlie".to_string(),
            amount: 200,
        };
        
        assert_eq!(deposit.apply(&mut storage), Err(TxError::InvalidAccount));
    }

    #[test]
    fn test_deposit_negative_amount() {
        let mut storage = create_test_storage();
        let deposit = Deposit {
            account: "Alice".to_string(),
            amount: -200,
        };
        
        assert_eq!(deposit.apply(&mut storage), Err(TxError::InvalidAccount));
    }

    #[test]
    fn test_transfer_transaction() {
        let mut storage = create_test_storage();
        let transfer = Transfer {
            from: "Alice".to_string(),
            to: "Bob".to_string(),
            amount: 300,
        };
        
        assert!(transfer.apply(&mut storage).is_ok());
        assert_eq!(storage.get_balance(&"Alice".to_string()).unwrap(), 700);
        assert_eq!(storage.get_balance(&"Bob".to_string()).unwrap(), 800);
    }

    #[test]
    fn test_transfer_insufficient_funds() {
        let mut storage = create_test_storage();
        let transfer = Transfer {
            from: "Bob".to_string(),
            to: "Alice".to_string(),
            amount: 1000,
        };
        
        assert_eq!(transfer.apply(&mut storage), Err(TxError::InsufficientFunds));
        assert_eq!(storage.get_balance(&"Bob".to_string()).unwrap(), 500);
        assert_eq!(storage.get_balance(&"Alice".to_string()).unwrap(), 1000);
    }

    #[test]
    fn test_transfer_to_nonexistent_account() {
        let mut storage = create_test_storage();
        let transfer = Transfer {
            from: "Alice".to_string(),
            to: "Charlie".to_string(),
            amount: 300,
        };
        
        assert_eq!(transfer.apply(&mut storage), Err(TxError::InvalidAccount));
    }

    #[test]
    fn test_withdraw_transaction() {
        let mut storage = create_test_storage();
        let withdraw = Withdraw {
            account: "Alice".to_string(),
            amount: 300,
        };
        
        assert!(withdraw.apply(&mut storage).is_ok());
        assert_eq!(storage.get_balance(&"Alice".to_string()).unwrap(), 700);
    }

    #[test]
    fn test_withdraw_insufficient_funds() {
        let mut storage = create_test_storage();
        let withdraw = Withdraw {
            account: "Bob".to_string(),
            amount: 1000,
        };
        
        assert_eq!(withdraw.apply(&mut storage), Err(TxError::InsufficientFunds));
        assert_eq!(storage.get_balance(&"Bob".to_string()).unwrap(), 500);
    }

    #[test]
    fn test_withdraw_from_nonexistent_account() {
        let mut storage = create_test_storage();
        let withdraw = Withdraw {
            account: "Charlie".to_string(),
            amount: 100,
        };
        
        assert_eq!(withdraw.apply(&mut storage), Err(TxError::InvalidAccount));
    }
}