use chrono::Local;
use mysql::prelude::*;
use mysql::{params, Opts, OptsBuilder, Pool};
use serde::{Deserialize, Serialize};

use crate::scenarios::{all_definitions, ScenarioDef};

const DB_HOST: &str = "127.0.0.1";
const DB_PORT: u16 = 3306;
const DB_USER: &str = "root";
const DB_PASS: &str = "1234";
const DB_NAME: &str = "sicbo_tracker";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub id: i64,
    pub platform: String,
    pub scenario_id: i32,
    pub scenario_title: String,
    pub triggers_alert: bool,
    pub detected_date: String,
    pub detected_time: String,
    pub details: String,
    pub bet_side: Option<String>,
    pub chip_amount: Option<i32>,
    pub bet_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioStatSummary {
    pub scenario_id: i32,
    pub code: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub triggers_alert: bool,
    pub is_active: bool,
    pub total_count: i64,
    pub win_count: i64,
    pub loss_count: i64,
    pub miss_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbStatus {
    pub connected: bool,
    pub database: String,
    pub message: String,
}

pub struct Database {
    pool: Pool,
}

impl Database {
    /// Connects to local MySQL (root / 1234 on 127.0.0.1:3306), creates the
    /// `sicbo_tracker` database + tables if missing, and seeds all 16 scenarios.
    pub fn connect_and_init() -> Result<Self, String> {
        let base_opts = OptsBuilder::new()
            .ip_or_hostname(Some(DB_HOST))
            .tcp_port(DB_PORT)
            .user(Some(DB_USER))
            .pass(Some(DB_PASS));

        let base_pool = Pool::new(Opts::from(base_opts))
            .map_err(|e| format!("MySQL connection failed: {}", e))?;

        {
            let mut conn = base_pool
                .get_conn()
                .map_err(|e| format!("MySQL auth/connect failed: {}", e))?;

            conn.query_drop(format!(
                "CREATE DATABASE IF NOT EXISTS `{}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci",
                DB_NAME
            ))
            .map_err(|e| format!("Failed creating database: {}", e))?;
        }

        let db_opts = OptsBuilder::new()
            .ip_or_hostname(Some(DB_HOST))
            .tcp_port(DB_PORT)
            .user(Some(DB_USER))
            .pass(Some(DB_PASS))
            .db_name(Some(DB_NAME));

        let pool = Pool::new(Opts::from(db_opts))
            .map_err(|e| format!("MySQL pool init failed: {}", e))?;

        let db = Self { pool };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB get_conn failed: {}", e))?;

        conn.query_drop(
            r"CREATE TABLE IF NOT EXISTS scenarios (
                id INT PRIMARY KEY,
                code VARCHAR(64) NOT NULL,
                title VARCHAR(120) NOT NULL,
                description VARCHAR(255) NOT NULL,
                category VARCHAR(64) NOT NULL,
                triggers_alert TINYINT(1) NOT NULL DEFAULT 0,
                is_active TINYINT(1) NOT NULL DEFAULT 1
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4",
        )
        .map_err(|e| format!("Failed creating scenarios table: {}", e))?;

        conn.query_drop(
            r"CREATE TABLE IF NOT EXISTS detection_history (
                id BIGINT AUTO_INCREMENT PRIMARY KEY,
                platform VARCHAR(16) NOT NULL,
                scenario_id INT NOT NULL,
                detected_date DATE NOT NULL,
                detected_time TIME NOT NULL,
                detected_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                details VARCHAR(255) NOT NULL,
                bet_side VARCHAR(16) NULL,
                chip_amount INT NULL,
                bet_status ENUM('WIN', 'LOSS', 'MISS') NOT NULL DEFAULT 'MISS',
                CONSTRAINT fk_history_scenario FOREIGN KEY (scenario_id) REFERENCES scenarios(id),
                INDEX idx_platform_scenario (platform, scenario_id, id DESC),
                INDEX idx_platform_recent (platform, id DESC)
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4",
        )
        .map_err(|e| format!("Failed creating detection_history table: {}", e))?;

        // Seed / sync all scenario definitions
        for def in all_definitions() {
            conn.exec_drop(
                r"INSERT INTO scenarios (id, code, title, description, category, triggers_alert, is_active)
                  VALUES (:id, :code, :title, :description, :category, :triggers_alert, :is_active)
                  ON DUPLICATE KEY UPDATE
                    code = VALUES(code),
                    title = VALUES(title),
                    description = VALUES(description),
                    category = VALUES(category),
                    triggers_alert = VALUES(triggers_alert),
                    is_active = VALUES(is_active)",
                params! {
                    "id" => def.id,
                    "code" => def.code,
                    "title" => def.title,
                    "description" => def.description,
                    "category" => def.category,
                    "triggers_alert" => def.triggers_alert,
                    "is_active" => def.is_active,
                },
            )
            .map_err(|e| format!("Failed seeding scenario {}: {}", def.id, e))?;
        }

        Ok(())
    }

    pub fn insert_detection(
        &self,
        platform: &str,
        scenario_id: i32,
        details: &str,
    ) -> Result<HistoryRecord, String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        let now = Local::now();
        let date_str = now.format("%Y-%m-%d").to_string();
        let time_str = now.format("%H:%M:%S").to_string();

        conn.exec_drop(
            r"INSERT INTO detection_history
                (platform, scenario_id, detected_date, detected_time, details, bet_status)
              VALUES (:platform, :scenario_id, :detected_date, :detected_time, :details, 'MISS')",
            params! {
                "platform" => platform,
                "scenario_id" => scenario_id,
                "detected_date" => &date_str,
                "detected_time" => &time_str,
                "details" => details,
            },
        )
        .map_err(|e| format!("Failed inserting detection: {}", e))?;

        let new_id = conn.last_insert_id() as i64;
        self.get_record_by_id(new_id)?
            .ok_or_else(|| "Inserted detection not found".to_string())
    }

    pub fn update_bet_result(
        &self,
        record_id: i64,
        bet_status: &str,
        bet_side: Option<String>,
        chip_amount: Option<i32>,
    ) -> Result<HistoryRecord, String> {
        let normalized = match bet_status.to_uppercase().as_str() {
            "WIN" => "WIN",
            "LOSS" => "LOSS",
            "MISS" | "SKIP" | "SKIPPED" => "MISS",
            other => return Err(format!("Invalid bet status: {}", other)),
        };

        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        conn.exec_drop(
            r"UPDATE detection_history
              SET bet_status = :bet_status,
                  bet_side = COALESCE(:bet_side, bet_side),
                  chip_amount = COALESCE(:chip_amount, chip_amount)
              WHERE id = :id",
            params! {
                "id" => record_id,
                "bet_status" => normalized,
                "bet_side" => bet_side,
                "chip_amount" => chip_amount,
            },
        )
        .map_err(|e| format!("Failed updating bet status: {}", e))?;

        self.get_record_by_id(record_id)?
            .ok_or_else(|| format!("Record {} not found", record_id))
    }

    pub fn mark_bet_placed(
        &self,
        record_id: i64,
        bet_side: &str,
        chip_amount: i32,
    ) -> Result<HistoryRecord, String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        conn.exec_drop(
            r"UPDATE detection_history
              SET bet_side = :bet_side,
                  chip_amount = :chip_amount
              WHERE id = :id",
            params! {
                "id" => record_id,
                "bet_side" => bet_side,
                "chip_amount" => chip_amount,
            },
        )
        .map_err(|e| format!("Failed updating bet info: {}", e))?;

        self.get_record_by_id(record_id)?
            .ok_or_else(|| format!("Record {} not found", record_id))
    }

    pub fn get_record_by_id(&self, record_id: i64) -> Result<Option<HistoryRecord>, String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        let row: Option<(
            i64,
            String,
            i32,
            String,
            bool,
            String,
            String,
            String,
            Option<String>,
            Option<i32>,
            String,
        )> = conn
            .exec_first(
                r"SELECT h.id, h.platform, h.scenario_id, s.title, s.triggers_alert,
                         CAST(h.detected_date AS CHAR), CAST(h.detected_time AS CHAR),
                         h.details, h.bet_side, h.chip_amount, CAST(h.bet_status AS CHAR)
                  FROM detection_history h
                  JOIN scenarios s ON s.id = h.scenario_id
                  WHERE h.id = :id",
                params! { "id" => record_id },
            )
            .map_err(|e| format!("Failed querying record: {}", e))?;

        Ok(row.map(tuple_to_record))
    }

    pub fn get_history(
        &self,
        platform: &str,
        scenario_id: Option<i32>,
        limit: usize,
    ) -> Result<Vec<HistoryRecord>, String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        let rows: Vec<(
            i64,
            String,
            i32,
            String,
            bool,
            String,
            String,
            String,
            Option<String>,
            Option<i32>,
            String,
        )> = if let Some(sid) = scenario_id {
            conn.exec(
                r"SELECT h.id, h.platform, h.scenario_id, s.title, s.triggers_alert,
                         CAST(h.detected_date AS CHAR), CAST(h.detected_time AS CHAR),
                         h.details, h.bet_side, h.chip_amount, CAST(h.bet_status AS CHAR)
                  FROM detection_history h
                  JOIN scenarios s ON s.id = h.scenario_id
                  WHERE h.platform = :platform AND h.scenario_id = :scenario_id
                  ORDER BY h.id DESC
                  LIMIT :limit",
                params! {
                    "platform" => platform,
                    "scenario_id" => sid,
                    "limit" => limit as u64,
                },
            )
            .map_err(|e| format!("Failed querying history: {}", e))?
        } else {
            conn.exec(
                r"SELECT h.id, h.platform, h.scenario_id, s.title, s.triggers_alert,
                         CAST(h.detected_date AS CHAR), CAST(h.detected_time AS CHAR),
                         h.details, h.bet_side, h.chip_amount, CAST(h.bet_status AS CHAR)
                  FROM detection_history h
                  JOIN scenarios s ON s.id = h.scenario_id
                  WHERE h.platform = :platform
                  ORDER BY h.id DESC
                  LIMIT :limit",
                params! {
                    "platform" => platform,
                    "limit" => limit as u64,
                },
            )
            .map_err(|e| format!("Failed querying history: {}", e))?
        };

        Ok(rows.into_iter().map(tuple_to_record).collect())
    }

    pub fn get_scenario_stats(&self, platform: &str) -> Result<Vec<ScenarioStatSummary>, String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        let rows: Vec<(i32, String, String, String, String, bool, bool, i64, i64, i64, i64)> = conn
            .exec(
                r"SELECT s.id, s.code, s.title, s.description, s.category, s.triggers_alert, s.is_active,
                         COUNT(h.id) AS total_count,
                         COALESCE(SUM(CASE WHEN h.bet_status = 'WIN' THEN 1 ELSE 0 END), 0) AS win_count,
                         COALESCE(SUM(CASE WHEN h.bet_status = 'LOSS' THEN 1 ELSE 0 END), 0) AS loss_count,
                         COALESCE(SUM(CASE WHEN h.bet_status = 'MISS' THEN 1 ELSE 0 END), 0) AS miss_count
                  FROM scenarios s
                  LEFT JOIN detection_history h
                    ON h.scenario_id = s.id AND h.platform = :platform
                  GROUP BY s.id, s.code, s.title, s.description, s.category, s.triggers_alert, s.is_active
                  ORDER BY s.id ASC",
                params! { "platform" => platform },
            )
            .map_err(|e| format!("Failed querying scenario stats: {}", e))?;

        Ok(rows
            .into_iter()
            .map(
                |(
                    scenario_id,
                    code,
                    title,
                    description,
                    category,
                    triggers_alert,
                    is_active,
                    total_count,
                    win_count,
                    loss_count,
                    miss_count,
                )| ScenarioStatSummary {
                    scenario_id,
                    code,
                    title,
                    description,
                    category,
                    triggers_alert,
                    is_active,
                    total_count,
                    win_count,
                    loss_count,
                    miss_count,
                },
            )
            .collect())
    }

    pub fn clear_history(&self, platform: Option<&str>) -> Result<u64, String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        if let Some(p) = platform {
            conn.exec_drop(
                "DELETE FROM detection_history WHERE platform = :platform",
                params! { "platform" => p },
            )
            .map_err(|e| format!("Failed clearing platform history: {}", e))?;
        } else {
            conn.query_drop("DELETE FROM detection_history")
                .map_err(|e| format!("Failed clearing all history: {}", e))?;
        }

        Ok(conn.affected_rows())
    }

    pub fn list_scenarios(&self) -> Result<Vec<ScenarioDef>, String> {
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("DB connection error: {}", e))?;

        let rows: Vec<(i32, String, String, String, String, bool, bool)> = conn
            .query(
                "SELECT id, code, title, description, category, triggers_alert, is_active FROM scenarios ORDER BY id ASC",
            )
            .map_err(|e| format!("Failed listing scenarios: {}", e))?;

        Ok(rows
            .into_iter()
            .map(
                |(id, code, title, description, category, triggers_alert, is_active)| ScenarioDef {
                    id,
                    code,
                    title,
                    description,
                    category,
                    triggers_alert,
                    is_active,
                },
            )
            .collect())
    }
}

fn tuple_to_record(
    t: (
        i64,
        String,
        i32,
        String,
        bool,
        String,
        String,
        String,
        Option<String>,
        Option<i32>,
        String,
    ),
) -> HistoryRecord {
    HistoryRecord {
        id: t.0,
        platform: t.1,
        scenario_id: t.2,
        scenario_title: t.3,
        triggers_alert: t.4,
        detected_date: t.5,
        detected_time: t.6,
        details: t.7,
        bet_side: t.8,
        chip_amount: t.9,
        bet_status: t.10,
    }
}
