# 🚀 Riven API

Backend API built with **Rust**, **Axum**, and **SQLx**.

---

## 📦 Prerequisites

Before running this project, make sure the following tools are installed on your system:

### ✅ Rust & Cargo

Check that `cargo` is available:

```bash
cargo --version
```

If not installed, install Rust via the official installer:

👉 https://www.rust-lang.org/tools/install

---

### ✅ PostgreSQL

Ensure PostgreSQL is installed and running locally.

---

### ✅ SQLx CLI

This project uses **SQLx** for database migrations.

Install `sqlx-cli` using Cargo:

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

---

## ⚙️ Environment Setup

Create a `.env` file in the project root with the following content:

```env
DATABASE_URL=postgres://username:password@localhost:5432/riven_db
SECRET_KEY=encrypt123
```

> 🔒 `SECRET_KEY` is used for encrypting sensitive data in the database.

---

## 🗄️ Database Setup

Follow these steps **in order** to prepare the database.

### 1️⃣ Initialize Database

Run the following script to:
- Create the database
- Enable required PostgreSQL extensions (`uuid-ossp`, `pgcrypto`, etc.)

```bash
./dbsetup-init.sh
```

If you encounter a permission error, run:

```bash
chmod +x dbsetup-init.sh
```

---

### 2️⃣ Run Database Migrations

After the database is initialized, apply all migrations:

```bash
sqlx migrate run
```

This will create all required tables and schemas.

---

## ▶️ Run the Application

Once the database is ready, start the server:

```bash
cargo run
```

The API will be available at:

```text
http://localhost:3000
```

---

## 📋 Quick Start Summary

```text
1. Install Rust & Cargo
2. Install sqlx-cli
3. Create .env file
4. ./dbsetup-init.sh
5. sqlx migrate run
6. cargo run
```

---

## 🎉 Done!

Your environment is ready and the application is running 🚀

Happy coding!

