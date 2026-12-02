-- Sic Bo Pattern Tracker — Local MySQL Schema (root / 1234 @ localhost:3306)
-- Note: The desktop app automatically creates this database, tables, and seeds
-- all 16 scenario rows on startup. This file is provided for reference/manual inspection.

CREATE DATABASE IF NOT EXISTS `sicbo_tracker`
  CHARACTER SET utf8mb4
  COLLATE utf8mb4_unicode_ci;

USE `sicbo_tracker`;

CREATE TABLE IF NOT EXISTS scenarios (
    id INT PRIMARY KEY,
    code VARCHAR(64) NOT NULL,
    title VARCHAR(120) NOT NULL,
    description VARCHAR(255) NOT NULL,
    category VARCHAR(64) NOT NULL,
    triggers_alert TINYINT(1) NOT NULL DEFAULT 0,
    is_active TINYINT(1) NOT NULL DEFAULT 1
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS detection_history (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    platform VARCHAR(16) NOT NULL COMMENT '1x or ls',
    scenario_id INT NOT NULL,
    detected_date DATE NOT NULL,
    detected_time TIME NOT NULL,
    detected_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    details VARCHAR(255) NOT NULL,
    bet_side VARCHAR(16) NULL COMMENT 'BIG or SMALL',
    chip_amount INT NULL,
    bet_status ENUM('WIN', 'LOSS', 'MISS') NOT NULL DEFAULT 'MISS',
    CONSTRAINT fk_history_scenario FOREIGN KEY (scenario_id) REFERENCES scenarios(id),
    INDEX idx_platform_scenario (platform, scenario_id, id DESC),
    INDEX idx_platform_recent (platform, id DESC)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
