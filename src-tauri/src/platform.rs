use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const ONEX_URL: &str = "https://lk.1x-bet.mobi/en/casino-search?game=56264";
pub const LS_URL: &str = "https://www.ls.bet/casino/games/tim-sic-bo-wf";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    #[serde(rename = "1x")]
    OneXBet,
    #[serde(rename = "ls")]
    LsBet,
}

impl Platform {
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "1x" | "1xbet" => Ok(Platform::OneXBet),
            "ls" | "lsbet" => Ok(Platform::LsBet),
            _ => Err(format!("Unknown platform: {}", s)),
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Platform::OneXBet => "1x",
            Platform::LsBet => "ls",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Platform::OneXBet => "1xBet Mega Sic Bo",
            Platform::LsBet => "LS Bet Sic Bo",
        }
    }

    pub fn game_url(&self) -> &'static str {
        match self {
            Platform::OneXBet => ONEX_URL,
            Platform::LsBet => LS_URL,
        }
    }

    pub fn grid_cols(&self) -> usize {
        match self {
            Platform::OneXBet => 19,
            Platform::LsBet => 18,
        }
    }

    pub fn grid_rows(&self) -> usize {
        6
    }

    pub fn default_chip(&self) -> i32 {
        match self {
            Platform::OneXBet => 50,
            Platform::LsBet => 25,
        }
    }

    pub fn chips(&self) -> &'static [i32] {
        match self {
            Platform::OneXBet => &[50, 250, 500, 2500],
            Platform::LsBet => &[25, 100, 250, 500, 1000],
        }
    }

    /// 1xBet requires clicking BIG/SMALL box first, then chip.
    /// LS Bet requires selecting chip first, then clicking BIG/SMALL box.
    pub fn click_chip_first(&self) -> bool {
        match self {
            Platform::OneXBet => false,
            Platform::LsBet => true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CalibrationConfig {
    pub grid_top_left: Point,
    pub grid_bottom_right: Point,
    pub btn_big: Point,
    pub btn_small: Point,
    #[serde(default)]
    pub btn_any_triple: Point,
    /// Map of chip denomination string (e.g. "50", "250") -> screen Point
    #[serde(default)]
    pub chips: HashMap<String, Point>,
}

impl CalibrationConfig {
    pub fn chip_point(&self, chip_val: i32) -> Option<&Point> {
        self.chips.get(&chip_val.to_string()).filter(|p| p.x > 0 || p.y > 0)
    }

    pub fn find_clicked_chip(&self, mx: i32, my: i32, radius: i32) -> Option<i32> {
        for (k, pt) in &self.chips {
            if pt.x == 0 && pt.y == 0 {
                continue;
            }
            let dx = mx - pt.x;
            let dy = my - pt.y;
            if dx * dx + dy * dy <= radius * radius {
                if let Ok(val) = k.parse::<i32>() {
                    return Some(val);
                }
            }
        }
        None
    }

    pub fn find_clicked_side(&self, mx: i32, my: i32, radius: i32) -> Option<&'static str> {
        if self.btn_big.x > 0 || self.btn_big.y > 0 {
            let dx = mx - self.btn_big.x;
            let dy = my - self.btn_big.y;
            if dx * dx + dy * dy <= radius * radius {
                return Some("BIG");
            }
        }
        if self.btn_small.x > 0 || self.btn_small.y > 0 {
            let dx = mx - self.btn_small.x;
            let dy = my - self.btn_small.y;
            if dx * dx + dy * dy <= radius * radius {
                return Some("SMALL");
            }
        }
        None
    }
}

/// Platform-specific pixel RGB cell classifier preserving exact tuned thresholds
/// from the 1xBet and LS Bet tracker projects.
pub fn classify_cell_area(platform: Platform, img: &RgbaImage, cx: i32, cy: i32) -> char {
    match platform {
        Platform::OneXBet => classify_1xbet_cell(img, cx, cy),
        Platform::LsBet => classify_lsbet_cell(img, cx, cy),
    }
}

fn classify_1xbet_cell(img: &RgbaImage, cx: i32, cy: i32) -> char {
    let mut b_votes = 0;
    let mut s_votes = 0;
    let mut t_votes = 0;

    for dx in -4..=4 {
        for dy in -4..=4 {
            let px = cx + dx;
            let py = cy + dy;
            if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                let p = img.get_pixel(px as u32, py as u32);
                let (r, g, b) = (p[0] as i32, p[1] as i32, p[2] as i32);

                if r > 180 && g > 180 && b > 180 && (r - b).abs() < 35 {
                    s_votes += 1;
                } else if r > 160 && g > 110 && (r - b) >= 40 && (g - b) >= 20 {
                    b_votes += 1;
                } else if r > 155 && (r - g) >= 65 && (r - b) >= 65 {
                    t_votes += 1;
                }
            }
        }
    }

    if t_votes >= 5 {
        'T'
    } else if b_votes >= 5 && b_votes >= s_votes {
        'B'
    } else if s_votes >= 5 {
        'S'
    } else {
        'E'
    }
}

fn classify_lsbet_cell(img: &RgbaImage, cx: i32, cy: i32) -> char {
    let mut b_votes = 0;
    let mut s_votes = 0;
    let mut t_votes = 0;

    for dx in -5..=5 {
        for dy in -5..=5 {
            let px = cx + dx;
            let py = cy + dy;
            if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                let p = img.get_pixel(px as u32, py as u32);
                let (r, g, b) = (p[0] as i32, p[1] as i32, p[2] as i32);

                if r >= 210 && g >= 195 && b >= 175 && (r - b).abs() < 45 {
                    s_votes += 1;
                } else if r >= 145
                    && r <= 208
                    && g >= 115
                    && b >= 85
                    && (r - b) >= 42
                    && (g - b) >= 18
                {
                    b_votes += 1;
                } else if r >= 140 && (r - g) >= 65 && (r - b) >= 65 {
                    t_votes += 1;
                }
            }
        }
    }

    if t_votes >= 8 {
        'T'
    } else if s_votes >= 8 && s_votes > b_votes {
        'S'
    } else if b_votes >= 8 {
        'B'
    } else {
        'E'
    }
}

/// Samples the roadmap grid for the given platform into a Vec of columns (each 6 rows).
pub fn sample_grid(platform: Platform, img: &RgbaImage, cfg: &CalibrationConfig) -> Vec<[char; 6]> {
    let cols = platform.grid_cols();
    let rows = platform.grid_rows();
    let mut grid = vec![['E'; 6]; cols];

    let dx = (cfg.grid_bottom_right.x - cfg.grid_top_left.x) as f32 / (cols - 1) as f32;
    let dy = (cfg.grid_bottom_right.y - cfg.grid_top_left.y) as f32 / (rows - 1) as f32;

    for c in 0..cols {
        for r in 0..rows {
            let px = (cfg.grid_top_left.x as f32 + c as f32 * dx).round() as i32;
            let py = (cfg.grid_top_left.y as f32 + r as f32 * dy).round() as i32;
            grid[c][r] = classify_cell_area(platform, img, px, py);
        }
    }

    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn solid_patch(r: u8, g: u8, b: u8) -> RgbaImage {
        let mut img = RgbaImage::new(20, 20);
        for pixel in img.pixels_mut() {
            *pixel = Rgba([r, g, b, 255]);
        }
        img
    }

    #[test]
    fn classifies_1xbet_and_lsbet_colors() {
        // 1xBet colors
        assert_eq!(classify_cell_area(Platform::OneXBet, &solid_patch(230, 230, 230), 10, 10), 'S');
        assert_eq!(classify_cell_area(Platform::OneXBet, &solid_patch(220, 160, 40), 10, 10), 'B');
        assert_eq!(classify_cell_area(Platform::OneXBet, &solid_patch(200, 40, 40), 10, 10), 'T');
        assert_eq!(classify_cell_area(Platform::OneXBet, &solid_patch(20, 20, 25), 10, 10), 'E');

        // LS Bet colors
        assert_eq!(classify_cell_area(Platform::LsBet, &solid_patch(252, 239, 223), 10, 10), 'S');
        assert_eq!(classify_cell_area(Platform::LsBet, &solid_patch(186, 154, 126), 10, 10), 'B');
        assert_eq!(classify_cell_area(Platform::LsBet, &solid_patch(183, 47, 47), 10, 10), 'T');
        assert_eq!(classify_cell_area(Platform::LsBet, &solid_patch(55, 33, 17), 10, 10), 'E');
    }
}
