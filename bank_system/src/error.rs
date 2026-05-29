use std::fmt;
use std::io;

#[derive(Debug)]
pub enum BankError {
    UserNotFound(String),
    InsufficientFunds { user: String, balance: i64, requested: i64 },
    InvalidAmount(String),
    FileError(String),
    EmptyStorage,
    OperationFailed(String),
}

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BankError::UserNotFound(name) => write!(f, "Пользователь '{}' не найден", name),
            BankError::InsufficientFunds { user, balance, requested } => {
                write!(f, "Недостаточно средств у пользователя '{}'. Баланс: {}, запрошено: {}", user, balance, requested)
            }
            BankError::InvalidAmount(msg) => write!(f, "Некорректная сумма: {}", msg),
            BankError::FileError(msg) => write!(f, "Ошибка файла: {}", msg),
            BankError::EmptyStorage => write!(f, "Хранилище пустое"),
            BankError::OperationFailed(msg) => write!(f, "Операция не удалась: {}", msg),
        }
    }
}

impl std::error::Error for BankError {}

impl From<io::Error> for BankError {
    fn from(err: io::Error) -> Self {
        BankError::FileError(err.to_string())
    }
}

impl From<std::num::ParseIntError> for BankError {
    fn from(err: std::num::ParseIntError) -> Self {
        BankError::InvalidAmount(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, BankError>;