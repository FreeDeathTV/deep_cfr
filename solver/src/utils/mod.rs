// Utility functions for Deep CFR solver
// This module contains helper functions and common utilities

pub mod prelude {
    pub use std::time::{Duration, Instant};
    pub use std::collections::HashMap;
    pub use std::fs;
    pub use std::io;
    pub use serde::{Serialize, Deserialize};
    pub use serde_json;
}

pub fn parse_grid_size(grid: &str) -> Result<[usize; 2], String> {
    let parts: Vec<&str> = grid.split('x').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid grid format: {}", grid));
    }
    let rows = parts[0].parse::<usize>().map_err(|_| format!("Invalid rows: {}", parts[0]))?;
    let cols = parts[1].parse::<usize>().map_err(|_| format!("Invalid cols: {}", parts[1]))?;
    Ok([rows, cols])
}

pub fn validate_grid_size(grid: [usize; 2]) -> Result<(), String> {
    let valid_sizes = vec![[2,2], [5,5], [10,10], [25,25], [50,50]];
    if !valid_sizes.contains(&grid) {
        return Err(format!("Invalid grid size: {}x{}", grid[0], grid[1]));
    }
    Ok(())
}

pub fn get_time_limit(grid: [usize; 2]) -> u64 {
    match grid {
        [2,2] => 60,
        [5,5] => 300,
        [10,10] => 900,
        [25,25] => 1800,
        [50,50] => 3600,
        _ => 300, // Default
    }
}

pub fn save_results(filename: &str, _results: &Vec<f64>) -> Result<(), String> {
    use crate::utils::prelude::*;
    let json = serde_json::to_string_pretty(_results).map_err(|e| e.to_string())?;
    fs::write(filename, json).map_err(|e| e.to_string())?;
    Ok(())
}
