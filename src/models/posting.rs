use serde::{Deserialize, Serialize};
use uuid::Uuid;
use bigdecimal::BigDecimal;
use sqlx::Type;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[sqlx(type_name = "posting_side", rename_all = "lowercase")]
pub enum PostingSide {
    Debit,
    Credit,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Posting {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub account_id: Uuid,
    pub amount: BigDecimal,
    pub side: PostingSide,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePosting {
    pub account_id: Uuid,
    pub amount: BigDecimal,
    pub side: PostingSide,
}

// impl CreatePosting {
//     pub fn validate(&self) -> Result<(), crate::utils::error::AppError> {
//         if self.amount <= BigDecimal::from(0) {
//             return Err(crate::utils::error::AppError::new(
//                 axum::http::StatusCode::BAD_REQUEST,
//                 "Posting amount must be positive",
//             ));
//         }
//         Ok(())
//     }
// }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionPostings {
    pub postings: Vec<CreatePosting>,
}

// impl TransactionPostings {
//     pub fn validate_double_entry(&self) -> Result<(), crate::utils::error::AppError> {
//         let mut total_debit = BigDecimal::from(0);
//         let mut total_credit = BigDecimal::from(0);
        
//         for posting in &self.postings {
//             match posting.side {
//                 PostingSide::Debit => total_debit += &posting.amount,
//                 PostingSide::Credit => total_credit += &posting.amount,
//             }
//         }
        
//         if total_debit != total_credit {
//             return Err(crate::utils::error::AppError::new(
//                 axum::http::StatusCode::BAD_REQUEST,
//                 format!("Double-entry violation: debits ({}) must equal credits ({})", total_debit, total_credit),
//             ));
//         }
        
//         if self.postings.len() < 2 {
//             return Err(crate::utils::error::AppError::new(
//                 axum::http::StatusCode::BAD_REQUEST,
//                 "Transaction must have at least 2 postings",
//             ));
//         }
        
//         Ok(())
//     }
// }