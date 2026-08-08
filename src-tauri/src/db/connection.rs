//! 数据库连接管理 —— 技术设计 6.1
//! 数据库文件位置：{用户数据目录}/richeng/data.db
//! WAL 模式兼顾写入性能与并发读取安全；Schema 迁移内嵌 SQL 顺序执行。
use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::errors::AppResult;

/// 应用全局数据库状态：单连接 + Mutex 互斥（M1 简化，后续可演进为读写分离）。
pub struct DbState(pub Mutex<Connection>);

/// 迁移脚本清单（顺序执行，版本号记录在 _migrations 表）
const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("migrations/001_init.sql")),
    (2, include_str!("migrations/002_fts.sql")),
    (3, include_str!("migrations/003_fts_trigram.sql")),
    (4, include_str!("migrations/004_rrule_exdates.sql")),
    (5, include_str!("migrations/005_focus_label.sql")),
];

/// 初始化数据库：建目录、开 WAL、执行迁移。
pub fn init_db(app_data_dir: &Path) -> AppResult<Connection> {
    std::fs::create_dir_all(app_data_dir)?;
    let db_path = app_data_dir.join("data.db");
    let conn = Connection::open(db_path)?;

    // 开启 WAL 模式 + 外键约束（技术设计铁律 7）
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;

    run_migrations(&conn)?;

    log::info!("richeng 数据库初始化完成");
    Ok(conn)
}

/// 顺序执行未应用的迁移。
pub fn run_migrations(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _migrations (
            version     INTEGER PRIMARY KEY,
            applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;

    for (version, sql) in MIGRATIONS {
        let applied: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM _migrations WHERE version = ?1)",
            rusqlite::params![version],
            |row| row.get(0),
        )?;
        if !applied {
            conn.execute_batch(sql)?;
            conn.execute(
                "INSERT OR IGNORE INTO _migrations (version) VALUES (?1)",
                rusqlite::params![version],
            )?;
            log::info!("已应用迁移 v{version}");
        }
    }

    // 动态补列：对旧库（001 之前建的）补 exdates 列
    ensure_column(conn, "events", "exdates", "TEXT DEFAULT '[]'")?;

    Ok(())
}

/// 确保某表有某列，缺则用 ALTER TABLE 补（SQLite ALTER 不支持 IF NOT EXISTS）
fn ensure_column(conn: &Connection, table: &str, column: &str, type_def: &str) -> AppResult<()> {
    let has: bool = conn.query_row(
        &format!("SELECT EXISTS(SELECT 1 FROM pragma_table_info('{table}') WHERE name = '{column}')"),
        [],
        |row| row.get(0),
    )?;
    if !has {
        conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {column} {type_def}"), [])?;
        log::info!("已补列: {table}.{column}");
    }
    Ok(())
}
