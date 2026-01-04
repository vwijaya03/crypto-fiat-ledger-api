use std::sync::Arc;
use sqlx::PgPool;

use crate::db::repository::user_repository::{UserRepository, UserRepo};

pub mod repository;

// use repository::{
//     user_repository::UserRepository
//     // company_repository::CompanyRepositoryImpl,
//     // product_repository::ProductRepositoryImpl,
// };

pub struct Repositories {
    pub user: Arc<dyn UserRepo>,
    // pub company: Arc<CompanyRepositoryImpl>,
    // pub product: Arc<ProductRepositoryImpl>,
}

impl Repositories {
    pub fn new(pool: Arc<PgPool>, secret_key: Arc<String>) -> Self {
        Self {
            user: Arc::new(UserRepository::new(pool.clone(), secret_key.clone())),
            // company: Arc::new(CompanyRepositoryImpl {
            //     pool: pool.clone(),
            //     secret_key: secret_key.clone(),
            // }),
            // product: Arc::new(ProductRepositoryImpl {
            //     pool: pool.clone(),
            //     secret_key: secret_key.clone(),
            // }),
        }
    }
}