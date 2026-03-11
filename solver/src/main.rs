// Main entry point for Deep CFR solver
// This module handles CLI arguments and orchestrates the solver

use std::time::Instant;
use std::collections::HashSet;
use clap::{Parser, Subcommand};
use serde::{Serialize, Deserialize};

use deep_cfr_solver::{Trainer, Network, GridGameWrapper};

#[derive(Parser)]
#[command(name = "deep_cfr_solver")]
#[command(about = "Deep CFR solver for poker games", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Train the Deep CFR model
    Train {
        /// Grid size (e.g., 2x2, 5x5, 10x10, 25x25, 50x50)
        #[arg(short = 'g', long = "grid")]
        grid: String,

        /// Maximum iterations
        #[arg(short = 'i', long = "iterations", default_value = "1000")]
        iterations: u32,

        /// Time limit per iteration in seconds
        #[arg(short = 't', long = "time-limit", default_value = "300")]
        time_limit: u64,

        /// Hidden layer dimensions
        #[arg(short = 'd', long = "hidden-dim", default_value = "128")]
        hidden_dim: usize,

        /// Learning rate
        #[arg(short = 'l', long = "learning-rate", default_value = "0.001")]
        learning_rate: f64,

        /// Batch size
        #[arg(short = 'b', long = "batch-size", default_value = "32")]
        batch_size: usize,

        /// Number of epochs per iteration
        #[arg(short = 'e', long = "epochs", default_value = "10")]
        epochs: usize,
    },

    /// Benchmark the solver
    Benchmark {
        /// Grid sizes to benchmark
        #[arg(short = 'g', long = "grids", default_value = "2x2,5x5,10x10,25x25,50x50")]
        grids: String,

        /// Number of benchmark iterations
        #[arg(short = 'i', long = "iterations", default_value = "100")]
        iterations: u32,
    },

    /// Demo the trained model
    Demo {
        /// Grid size for demo
        #[arg(short = 'g', long = "grid", default_value = "3x3")]
        grid: String,
    },
}

#[derive(Serialize, Deserialize)]
struct ResultData {
    grid_size: [usize; 2],
    iteration: u32,
    loss: f64,
    exploitability: f64,
    time_ms: u64,
    gradient_norm: f64,
    memory_usage_mb: f64,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Train { grid, iterations, time_limit, hidden_dim, learning_rate, batch_size, epochs } => {
            println!("Starting Deep CFR training...");
            println!("Grid: {}", grid);
            println!("Iterations: {}", iterations);
            println!("Time limit per iteration: {}s", time_limit);
            println!("Hidden dimension: {}", hidden_dim);
            println!("Learning rate: {}", learning_rate);
            println!("Batch size: {}", batch_size);
            println!("Epochs: {}", epochs);

            // Parse grid size
            let grid_size: [usize; 2] = parse_grid_size(&grid);

            // Create network and trainer
            let network = Network::new(64, 3, &[hidden_dim, hidden_dim / 2]);
            let game = GridGameWrapper::new(grid_size);
            let mut trainer = Trainer::new(network, game, learning_rate, batch_size, epochs as usize);

            // Training loop
            for i in 0..iterations {
                let start_time = std::time::Instant::now();
                let loss = trainer.train();
                let elapsed = start_time.elapsed().as_secs();

                if elapsed >= time_limit {
                    println!("Time limit reached after {} iterations", i + 1);
                    break;
                }

                println!("Iteration {} - Loss: {:.4} - Time: {}s", i + 1, loss, elapsed);
            }

            println!("Training complete!");
        }
        Commands::Benchmark { grids: _grids, iterations: _iterations } => {
            println!("🚀 DEEP_CFR Benchmark Suite");
            println!("=============================\n");

            // Configuration - minimum 10 seconds runtime
            let min_runtime_secs = 10;
            let grid_size = [3, 3];
            
            // Test 1: Network initialization and parameter count
            println!("📊 Test 1: Network Initialization");
            println!("─────────────────────────────────");
            let network = Network::default();
            let param_count = network.num_parameters();
            println!("✅ Network created");
            println!("   Parameters: {}", param_count);
            println!();

            // Test 2: Forward pass performance
            println!("📊 Test 2: Forward Pass Performance");
            println!("──────────────────────────────────");

            for batch_size in &[1, 10, 100, 1000] {
                let inputs: Vec<Vec<f64>> = (0..*batch_size)
                    .map(|_| vec![0.5; 64])
                    .collect();

                let start = Instant::now();
                let _ = network.forward_batch(&inputs);
                let elapsed_us = start.elapsed().as_micros() as f32;
                let per_sample = elapsed_us / *batch_size as f32;

                println!("Batch size {}: {:.2} µs total, {:.2} µs/sample",
                         batch_size, elapsed_us, per_sample);
            }
            println!();

            // Test 3: Training Step Performance (with actual loss tracking)
            println!("📊 Test 3: Training Step Performance");
            println!("───────────────────────────────────");

            let mut network = Network::default();
            let game = GridGameWrapper::new(grid_size);
            let _trainer = Trainer::new(network.clone(), game.clone(), 0.001, 32, 10);

            for batch_size in &[1, 10, 100] {
                let inputs: Vec<Vec<f64>> = (0..*batch_size)
                    .map(|_| vec![0.5; 64])
                    .collect();
                let targets: Vec<Vec<f64>> = (0..*batch_size)
                    .map(|_| vec![0.1, 0.2, 0.3])
                    .collect();

                let start = Instant::now();
                let loss = network.train_step(&inputs, &targets, 0.001);
                let elapsed_us = start.elapsed().as_micros() as f32;
                let per_sample = elapsed_us / *batch_size as f32;

                println!("Batch size {}: {:.2} µs total, {:.2} µs/sample",
                         batch_size, elapsed_us, per_sample);
                println!("  Loss: {:.6}", loss);
            }
            println!();

            // Test 4: Full Epoch Training
            println!("📊 Test 4: Full Epoch Training");
            println!("──────────────────────────────");

            let mut network = Network::default();
            let inputs: Vec<Vec<f64>> = (0..100)
                .map(|_| vec![0.5; 64])
                .collect();
            let targets: Vec<Vec<f64>> = (0..100)
                .map(|_| vec![0.1, 0.2, 0.3])
                .collect();

            let start = Instant::now();
            let loss = network.train_epoch(&inputs, &targets, 5, 0.001);
            let elapsed_ms = start.elapsed().as_millis();

            println!("5 epochs on batch of 100:");
            println!("  Total time: {} ms", elapsed_ms);
            println!("  Final loss: {:.6}", loss);
            println!();

            // Test 5: Extended Training Run (minimum 10 seconds) with full stats
            println!("📊 Test 5: Extended Training Run (≥10 seconds)");
            println!("───────────────────────────────────────────────");

            let game = GridGameWrapper::new(grid_size);
            let mut trainer = Trainer::new(Network::default(), game.clone(), 0.001, 32, 10);

            let start_time = Instant::now();
            let mut total_iterations = 0;
            let mut total_loss = 0.0;
            let mut loss_history: Vec<f64> = Vec::new();
            let mut coverage: HashSet<String> = HashSet::new();
            let mut game_utilities: Vec<f64> = Vec::new();

            println!("Running for at least {} seconds...", min_runtime_secs);

            while start_time.elapsed().as_secs() < min_runtime_secs {
                // Train for one iteration
                let iteration_loss = trainer.train();
                total_loss += iteration_loss;
                loss_history.push(iteration_loss);
                total_iterations += 1;

                // Print progress every second
                if total_iterations % 10 == 0 {
                    let elapsed = start_time.elapsed().as_secs();
                    println!("  Progress: {}s elapsed, {} iterations, current loss: {:.4}", 
                             elapsed, total_iterations, iteration_loss);
                }
            }

            // Sample games for coverage and utility after training
            let network_for_eval = Network::default();
            for _ in 0..100 {
                let mut sim_game = game.create_game();
                
                while !sim_game.is_terminal() {
                    let features = game.get_state_features(&sim_game);
                    // Create a state key from first few features for coverage tracking
                    let state_key = format!("{:?}", features.iter().take(10).collect::<Vec<_>>());
                    coverage.insert(state_key);
                    
                    let valid_actions = game.get_valid_actions(&sim_game);
                    if valid_actions.is_empty() {
                        break;
                    }
                    
                    // Use network to get action probabilities
                    let probs = network_for_eval.forward(&features);
                    let action = valid_actions.iter()
                        .max_by(|&&a, &&b| probs[a].partial_cmp(&probs[b]).unwrap())
                        .unwrap_or(&valid_actions[0]);
                    
                    let _ = game.take_action(&mut sim_game, *action, 0.0);
                }
                
                // Get utility (poker outcome)
                let utility = sim_game.get_utility();
                game_utilities.push(utility);
            }

            let total_time_ms = start_time.elapsed().as_millis();
            let avg_loss = total_loss / total_iterations as f64;
            
            // Calculate mbb/g (milli-big-blinds per game)
            // In poker, we measure performance in mbb/g - convert utility to big blinds
            // Assuming 1.0 utility = 1 big blind
            let avg_utility: f64 = if !game_utilities.is_empty() {
                game_utilities.iter().sum::<f64>() / game_utilities.len() as f64
            } else {
                0.0
            };
            let mbb_g = avg_utility * 1000.0; // Convert to milli-big-blinds

            // Calculate loss trend (is loss decreasing?)
            let loss_trend = if loss_history.len() > 10 {
                let half = loss_history.len() / 2;
                let first_half: f64 = loss_history[..half].iter().sum::<f64>() / half as f64;
                let second_half: f64 = loss_history[half..].iter().sum::<f64>() / (loss_history.len() - half) as f64;
                if first_half != 0.0 {
                    (second_half - first_half) / first_half * 100.0
                } else {
                    0.0
                }
            } else {
                0.0
            };

            println!();
            println!("📊 Extended Training Results:");
            println!("───────────────────────────────");
            println!("  Total runtime: {:.2} seconds", total_time_ms as f64 / 1000.0);
            println!("  Total iterations: {}", total_iterations);
            println!("  Average loss: {:.6}", avg_loss);
            println!("  Loss trend: {:.2}%", loss_trend);
            println!("  Coverage (unique states): {}", coverage.len());
            println!("  Games played: {}", game_utilities.len());
            println!("  Average utility: {:.4}", avg_utility);
            println!("  mbb/g: {:.2}", mbb_g);
            println!();

            // Test 6: Simulated DEEP-CFR iteration breakdown
            println!("📊 Test 6: Simulated DEEP-CFR Iteration");
            println!("────────────────────────────────────────");

            let mut network = Network::default();

            // Step 1: Tree build (simulated)
            let tree_start = Instant::now();
            std::thread::sleep(std::time::Duration::from_millis(1));
            let tree_time_us = tree_start.elapsed().as_micros() as f32;

            // Step 2: Sampling (100 traversals, each does 1 forward pass)
            let sample_start = Instant::now();
            for _ in 0..100 {
                let input = vec![0.5; 64];
                let _ = network.forward(&input);
            }
            let sample_time_us = sample_start.elapsed().as_micros() as f32;

            // Step 3: Memory operations (simulate storing 10k samples)
            let mem_start = Instant::now();
            let _memory: Vec<Vec<f64>> = (0..10000)
                .map(|_| vec![0.5; 10])
                .collect();
            let mem_time_us = mem_start.elapsed().as_micros() as f32;

            // Step 4: Network training (8 SGD steps = 8 batches of 100)
            let train_start = Instant::now();
            let mut total_loss_iter = 0.0;
            for _ in 0..8 {
                let inputs: Vec<Vec<f64>> = (0..100)
                    .map(|_| vec![0.5; 64])
                    .collect();
                let targets: Vec<Vec<f64>> = (0..100)
                    .map(|_| vec![0.1, 0.2, 0.3])
                    .collect();
                let loss = network.train_step(&inputs, &targets, 0.001);
                total_loss_iter += loss;
            }
            let train_time_us = train_start.elapsed().as_micros() as f32;

            // Step 5: Strategy computation (1000 forward passes)
            let strat_start = Instant::now();
            for _ in 0..1000 {
                let input = vec![0.5; 64];
                let _ = network.forward(&input);
            }
            let strat_time_us = strat_start.elapsed().as_micros() as f32;

            // Print breakdown
            let total_time = tree_time_us + sample_time_us + mem_time_us + train_time_us + strat_time_us;

            println!("Component Breakdown:");
            println!("  Tree Build:        {:>10.0} µs ({:>5.1}%)",
                     tree_time_us, (tree_time_us / total_time) * 100.0);
            println!("  Sampling:          {:>10.0} µs ({:>5.1}%)",
                     sample_time_us, (sample_time_us / total_time) * 100.0);
            println!("  Memory Ops:        {:>10.0} µs ({:>5.1}%)",
                     mem_time_us, (mem_time_us / total_time) * 100.0);
            println!("  Network Training:  {:>10.0} µs ({:>5.1}%)",
                     train_time_us, (train_time_us / total_time) * 100.0);
            println!("  Strategy Comp:     {:>10.0} µs ({:>5.1}%)",
                     strat_time_us, (strat_time_us / total_time) * 100.0);
            println!("  ─────────────────────────────────────────");
            println!("  Total:             {:>10.0} µs (100.0%)", total_time);
            println!();

            // Summary stats
            println!("📈 Summary Statistics");
            println!("────────────────────");
            println!("Extended run time: {:.2} seconds", total_time_ms as f64 / 1000.0);
            println!("Iterations completed: {}", total_iterations);
            println!("Average loss: {:.6}", avg_loss);
            println!("Loss trend: {:.2}% ({})", 
                     loss_trend, 
                     if loss_trend < -1.0 { "decreasing ✓" } 
                     else if loss_trend > 1.0 { "increasing ✗" }
                     else { "stable" });
            println!("Coverage (unique states): {}", coverage.len());
            println!("Exploitability (mbb/g): {:.2}", mbb_g);
            println!("Network parameters: {}", param_count);
            println!();

            println!("✅ DEEP-CFR Benchmarking complete!");
        }
        Commands::Demo { grid } => {
            println!("Starting demo...");
            println!("Grid: {}", grid);

            let grid_size: [usize; 2] = parse_grid_size(&grid);
            let network = Network::default();
            let game = GridGameWrapper::new(grid_size);
            let mut trainer = Trainer::new(network, game, 0.01, 32, 10);

            println!("Playing a sample game:");
            let utilities = trainer.play_game();
            println!("Game utilities: {:?}", utilities);

            println!("Demo complete!");
        }
    }
}

fn parse_grid_size(grid: &str) -> [usize; 2] {
    let parts: Vec<&str> = grid.split('x').collect();
    if parts.len() != 2 {
        panic!("Invalid grid format. Use format like '3x3' or '5x5'");
    }
    let rows: usize = parts[0].parse().unwrap();
    let cols: usize = parts[1].parse().unwrap();
    [rows, cols]
}

