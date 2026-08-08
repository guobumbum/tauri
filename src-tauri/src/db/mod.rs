//! 数据库访问层 —— 技术设计 3 / 6.1
//! SQLite WAL 模式 + foreign_keys=ON；单写入连接 Mutex 互斥；读写分离待后续优化。
pub mod connection;

pub use connection::{init_db, DbState};
