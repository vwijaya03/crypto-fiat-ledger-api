// src/models/transaction.rs
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use sha2::{Sha256, Digest};
use hex;
use sqlx::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[sqlx(type_name = "transaction_status", rename_all = "lowercase")]
pub enum TransactionStatus {
    Pending,
    Completed,
    Failed,
    Reversed,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Transaction {
    pub id: Uuid,
    pub ledger_id: Uuid,  // Added: Link to user's ledger
    pub description: String,
    pub status: TransactionStatus,
    pub previous_hash: Option<String>, // For hash chain
    pub hash: String, // Current transaction hash
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTransaction {
    pub ledger_id: Uuid,  // Added: Specify which ledger this belongs to
    pub description: String,
    pub postings: Vec<crate::models::posting::CreatePosting>,
}

// Response DTO that includes the transaction with its postings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionWithPostings {
    pub transaction: Transaction,
    pub postings: Vec<crate::models::posting::Posting>,
}

impl Transaction {
    pub fn calculate_hash(
        &self, 
        postings: &[crate::models::posting::Posting],
        salt: &str, // Added salt for additional security
    ) -> String {
        let mut hasher = Sha256::new();
        
        // Include ledger_id in hash for scope separation
        hasher.update(self.ledger_id.as_bytes());
        hasher.update(self.id.as_bytes());
        hasher.update(self.description.as_bytes());
        hasher.update(self.created_at.to_rfc3339().as_bytes());
        hasher.update(format!("{:?}", self.status).as_bytes());
        
        // Include all postings in hash
        for posting in postings {
            hasher.update(posting.account_id.as_bytes());
            hasher.update(posting.amount.to_string().as_bytes());
            hasher.update(format!("{:?}", posting.side).as_bytes());
        }
        
        // Chain with previous transaction
        if let Some(prev_hash) = &self.previous_hash {
            hasher.update(prev_hash.as_bytes());
        }
        
        // Add application-level salt to prevent hash manipulation
        hasher.update(salt.as_bytes());
        
        hex::encode(hasher.finalize())
    }

    // Helper to validate transaction integrity
    pub fn validate_hash(&self, postings: &[crate::models::posting::Posting], salt: &str) -> bool {
        self.calculate_hash(postings, salt) == self.hash
    }
}

// For hash chain verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HashChainVerification {
    pub is_valid: bool,
    pub invalid_transactions: Vec<Uuid>,
    pub last_valid_hash: Option<String>,
}