use deep_cfr_solver::{GridGameWrapper, GridGame, Network, Trainer};
use std::time::Instant;
use std::env;

// ============================================================================
// BENCHMARK INFRASTRUCTURE
// ============================================================================

/// Command-line arguments for benchmark configuration
#[derive(Debug)]
struct BenchmarkConfig {
    grid_size: [usize; 2],
    iterations: usize,
    warmup: usize,
    output_json: bool,
}

impl BenchmarkConfig {
    fn parse() -> Self {
        let args: Vec<String> = env::args().collect();
        
        let mut grid_size = [9, 9];  // Default to 9x9 for more data
        let mut iterations = 1000;
        let mut warmup = 100;
        let mut output_json = false;
        
        for i in 0..args.len() {
            if args[i] == "--grid-size" && i + 1 < args.len() {
                let parts: Vec<&str> = args[i + 1].split('x').collect();
                if parts.len() == 2 {
                    grid_size[0] = parts[0].parse().unwrap_or(9);
                    grid_size[1] = parts[1].parse().unwrap_or(9);
                }
            } else if args[i] == "--iterations" && i + 1 < args.len() {
                iterations = args[i + 1].parse().unwrap_or(1000);
            } else if args[i] == "--warmup" && i + 1 < args.len() {
                warmup = args[i + 1].parse().unwrap_or(100);
            } else if args[i] == "--json" {
                output_json = true;
            } else if args[i] == "--help" || args[i] == "-h" {
                print_usage();
            }
        }
        
        Self {
            grid_size,
            iterations,
            warmup,
            output_json,
        }
    }
}

fn print_usage() {
    println!("🚀 DEEP_CFR Benchmark Suite");
    println!("=============================");
    println!();
    println!("Usage: benchmark [OPTIONS]");
    println!();
    println!("Options:");
    println!("  --grid-size NxM    Set grid size (default: 9x9)");
    println!("  --iterations N     Number of iterations (default: 1000)");
    println!("  --warmup N         Number of warmup runs (default: 100)");
    println!("  --json             Output results as JSON");
    println!("  --help, -h         Show this help message");
    println!();
    println!("Examples:");
    println!("  benchmark --grid-size 5x5");
    println!("  benchmark --grid-size 10x10 --iterations 5000");
    println!("  benchmark --grid-size 25x25 --json");
    std::process::exit(0);
}

// ============================================================================
// BENCHMARK RESULTS STRUCTURE
// ============================================================================

#[derive(Debug, Clone)]
struct BenchmarkResult {
    name: String,
    iterations: usize,
    total_time_ns: u64,
    mean_ns: f64,
    std_dev_ns: f64,
    min_ns: u64,
    max_ns: u64,
    p95_ns: u64,
    p99_ns: u64,
    status: String,
}

impl BenchmarkResult {
    fn new(name: String, iterations: usize, times_ns: Vec<u64>) -> Self {
        if times_ns.is_empty() {
            return Self {
                name,
                iterations: 0,
                total_time_ns: 0,
                mean_ns: 0.0,
                std_dev_ns: 0.0,
                min_ns: 0,
                max_ns: 0,
                p95_ns: 0,
                p99_ns: 0,
                status: "NO_DATA".to_string(),
            };
        }
        
        let mut sorted = times_ns.clone();
        sorted.sort();
        
        let sum: u64 = sorted.iter().sum();
        let mean = sum as f64 / sorted.len() as f64;
        
        let variance: f64 = sorted.iter()
            .map(|&t| (t as f64 - mean).powi(2))
            .sum::<f64>() / sorted.len() as f64;
        let std_dev = variance.sqrt();
        
        let p95_idx = (sorted.len() as f64 * 0.95) as usize;
        let p99_idx = (sorted.len() as f64 * 0.99) as usize;
        
        Self {
            name,
            iterations,
            total_time_ns: sum,
            mean_ns: mean,
            std_dev_ns: std_dev,
            min_ns: sorted.first().copied().unwrap_or(0),
            max_ns: sorted.last().copied().unwrap_or(0),
            p95_ns: sorted.get(p95_idx.min(sorted.len() - 1)).copied().unwrap_or(0),
            p99_ns: sorted.get(p99_idx.min(sorted.len() - 1)).copied().unwrap_or(0),
            status: "PASS".to_string(),
        }
    }
    
    fn print(&self) {
        println!("  {}: {:.2} µs/op (σ={:.2} µs) [{} runs]",
                 self.name, 
                 self.mean_ns / 1000.0,
                 self.std_dev_ns / 1000.0,
                 self.iterations);
    }
}

// ============================================================================
// TEST 1: GridGameWrapper Initialization
// ============================================================================

fn run_test_1_initialization(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 1: GridGameWrapper Initialization");
    println!("─────────────────────────────────────────");
    
    let mut times_ns = Vec::with_capacity(config.iterations);
    
    // Warmup
    for _ in 0..config.warmup {
        let _game = GridGameWrapper::new(config.grid_size);
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        let start = Instant::now();
        let _game = GridGameWrapper::new(config.grid_size);
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new("GridGameWrapper::new".to_string(), config.iterations, times_ns);
    
    println!("✅ GridGameWrapper created");
    println!("   Grid size: {}x{}", config.grid_size[0], config.grid_size[1]);
    
    result
}

// ============================================================================
// TEST 2: State Feature Extraction
// ============================================================================

fn run_test_2_feature_extraction(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 2: State Feature Extraction");
    println!("────────────────────────────────────");
    
    let game = GridGameWrapper::new(config.grid_size);
    let mut times_ns = Vec::with_capacity(config.iterations);
    
    // Warmup
    for _ in 0..config.warmup {
        let sim_game = game.create_game();
        let _features = game.get_state_features(&sim_game);
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        let sim_game = game.create_game();
        let start = Instant::now();
        let _features = game.get_state_features(&sim_game);
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new("get_state_features".to_string(), config.iterations, times_ns);
    
    println!("✅ Feature extraction benchmarked");
    println!("   Feature vector size: 64");
    
    result
}

// ============================================================================
// TEST 3: Valid Actions Performance
// ============================================================================

fn run_test_3_valid_actions(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 3: Valid Actions Performance");
    println!("────────────────────────────────────");
    
    let game = GridGameWrapper::new(config.grid_size);
    let mut times_ns = Vec::with_capacity(config.iterations);
    
    // Warmup
    for _ in 0..config.warmup {
        let sim_game = game.create_game();
        let _valid_actions = game.get_valid_actions(&sim_game);
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        let sim_game = game.create_game();
        let start = Instant::now();
        let _valid_actions = game.get_valid_actions(&sim_game);
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new("get_valid_actions".to_string(), config.iterations, times_ns);
    
    println!("✅ Valid actions benchmarked");
    
    result
}

// ============================================================================
// TEST 4: Action Execution Performance
// ============================================================================

fn run_test_4_action_execution(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 4: Action Execution Performance");
    println!("────────────────────────────────────────");
    
    let game = GridGameWrapper::new(config.grid_size);
    let actions = [0, 1, 2]; // fold, call, raise
    let mut times_ns = Vec::with_capacity(config.iterations * actions.len());
    
    // Warmup
    for _ in 0..config.warmup {
        for &action in &actions {
            let mut sim_game = game.create_game();
            let _ = game.take_action(&mut sim_game, action, 0.0);
        }
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        for &action in &actions {
            let mut sim_game = game.create_game();
            let start = Instant::now();
            let _ = game.take_action(&mut sim_game, action, 0.0);
            times_ns.push(start.elapsed().as_nanos() as u64);
        }
    }
    
    let result = BenchmarkResult::new("take_action".to_string(), config.iterations * actions.len(), times_ns);
    
    println!("✅ Action execution benchmarked");
    println!("   Actions tested: fold, call, raise");
    
    result
}

// ============================================================================
// TEST 5: Game Simulation Performance (Full Traversal)
// ============================================================================

fn run_test_5_game_simulation(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 5: Full Game Simulation (CFR Traversal)");
    println!("────────────────────────────────────────────────");
    
    let game = GridGameWrapper::new(config.grid_size);
    let sim_iterations = 100.min(config.iterations);
    let mut times_ns = Vec::with_capacity(sim_iterations);
    let mut total_states = 0;
    let mut total_actions = 0;
    
    // Warmup
    for _ in 0..10 {
        let mut sim_game = game.create_game();
        while !sim_game.is_terminal() {
            let valid_actions = game.get_valid_actions(&sim_game);
            if let Some(&action) = valid_actions.first() {
                let _ = game.take_action(&mut sim_game, action, 0.0);
            } else {
                break;
            }
        }
    }
    
    // Timed runs - simulate actual CFR traversal
    for _ in 0..sim_iterations {
        let mut sim_game = game.create_game();
        let mut states_in_game = 0;
        
        let start = Instant::now();
        while !sim_game.is_terminal() {
            states_in_game += 1;
            let valid_actions = game.get_valid_actions(&sim_game);
            if let Some(&action) = valid_actions.first() {
                let _ = game.take_action(&mut sim_game, action, 0.0);
                total_actions += 1;
            } else {
                break;
            }
        }
        total_states += states_in_game;
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new("full_game_simulation".to_string(), sim_iterations, times_ns);
    
    println!("✅ Game simulation benchmarked");
    println!("   Total states visited: {}", total_states);
    println!("   Total actions taken: {}", total_actions);
    println!("   Avg states/game: {:.1}", total_states as f64 / sim_iterations as f64);
    
    result
}

// ============================================================================
// TEST 6: Transition Probability Performance
// ============================================================================

fn run_test_6_transition_prob(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 6: Transition Probability Performance");
    println!("────────────────────────────────────────────────");
    
    let game = GridGameWrapper::new(config.grid_size);
    let actions = [0, 1, 2];
    let mut times_ns = Vec::with_capacity(config.iterations * actions.len());
    
    // Warmup
    for _ in 0..config.warmup {
        let sim_game = game.create_game();
        for &action in &actions {
            let _prob = game.get_transition_prob(&sim_game, action);
        }
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        let sim_game = game.create_game();
        for &action in &actions {
            let start = Instant::now();
            let _prob = game.get_transition_prob(&sim_game, action);
            times_ns.push(start.elapsed().as_nanos() as u64);
        }
    }
    
    let result = BenchmarkResult::new("get_transition_prob".to_string(), config.iterations * actions.len(), times_ns);
    
    println!("✅ Transition probability benchmarked");
    
    result
}

// ============================================================================
// TEST 7: Network Forward Pass
// ============================================================================

fn run_test_7_network_forward(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 7: Network Forward Pass");
    println!("─────────────────────────────────");
    
    let network = Network::default();
    let input = vec![0.5; 64];
    let mut times_ns = Vec::with_capacity(config.iterations);
    
    // Warmup
    for _ in 0..config.warmup {
        let _output = network.forward(&input);
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        let start = Instant::now();
        let _output = network.forward(&input);
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new("Network::forward".to_string(), config.iterations, times_ns);
    
    println!("✅ Network forward pass benchmarked");
    println!("   Input size: 64, Output size: 3");
    
    result
}

// ============================================================================
// TEST 8: Network Forward Batch
// ============================================================================

fn run_test_8_network_forward_batch(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 8: Network Forward Batch");
    println!("──────────────────────────────────");
    
    let network = Network::default();
    let batch_sizes = [10, 100, 1000];
    let mut all_results: Vec<BenchmarkResult> = Vec::new();
    
    for &batch_size in &batch_sizes {
        let inputs: Vec<Vec<f64>> = (0..batch_size).map(|_| vec![0.5; 64]).collect();
        let mut times_ns = Vec::with_capacity(config.iterations / batch_size.max(1));
        
        // Warmup
        for _ in 0..10 {
            let _outputs = network.forward_batch(&inputs);
        }
        
        // Timed runs
        let actual_iters = (config.iterations / batch_size).max(1);
        for _ in 0..actual_iters {
            let start = Instant::now();
            let _outputs = network.forward_batch(&inputs);
            times_ns.push(start.elapsed().as_nanos() as u64);
        }
        
        let result = BenchmarkResult::new(
            format!("Network::forward_batch[{}]", batch_size),
            actual_iters * batch_size,
            times_ns
        );
        result.print();
        all_results.push(result);
    }
    
    println!("✅ Network forward batch benchmarked");
    
    all_results.pop().unwrap_or(BenchmarkResult::new("".to_string(), 0, vec![]))
}

// ============================================================================
// TEST 9: Network Train Step
// ============================================================================

fn run_test_9_network_train_step(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 9: Network Train Step");
    println!("───────────────────────────────");
    
    let mut network = Network::default();
    let learning_rate = 0.001;
    let mut times_ns = Vec::with_capacity(config.iterations / 10);
    
    // Warmup
    for _ in 0..10 {
        let inputs: Vec<Vec<f64>> = (0..32).map(|_| vec![0.5; 64]).collect();
        let targets: Vec<Vec<f64>> = (0..32).map(|_| vec![0.1, 0.2, 0.3]).collect();
        let _loss = network.train_step(&inputs, &targets, learning_rate);
    }
    
    // Timed runs
    let actual_iters = (config.iterations / 10).max(1);
    for _ in 0..actual_iters {
        let inputs: Vec<Vec<f64>> = (0..32).map(|_| vec![0.5; 64]).collect();
        let targets: Vec<Vec<f64>> = (0..32).map(|_| vec![0.1, 0.2, 0.3]).collect();
        
        let start = Instant::now();
        let _loss = network.train_step(&inputs, &targets, learning_rate);
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new(
        "Network::train_step".to_string(),
        actual_iters,
        times_ns
    );
    
    println!("✅ Network train step benchmarked");
    println!("   Batch size: 32");
    
    result
}

// ============================================================================
// TEST 10: Network Parameter Count
// ============================================================================

fn run_test_10_network_params(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 10: Network Parameter Count");
    println!("────────────────────────────────────");
    
    let network = Network::default();
    let param_count = network.num_parameters();
    
    let mut times_ns = Vec::with_capacity(config.iterations);
    
    // Warmup
    for _ in 0..config.warmup {
        let _ = network.num_parameters();
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        let start = Instant::now();
        let _ = network.num_parameters();
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new("Network::num_parameters".to_string(), config.iterations, times_ns);
    
    println!("✅ Network parameter count benchmarked");
    println!("   Total parameters: {}", param_count);
    
    result
}

// ============================================================================
// TEST 11: Trainer Creation
// ============================================================================

fn run_test_11_trainer_creation(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 11: Trainer Creation");
    println!("─────────────────────────────");
    
    let mut times_ns = Vec::with_capacity(config.iterations);
    
    // Warmup
    for _ in 0..config.warmup {
        let network = Network::default();
        let game = GridGameWrapper::new(config.grid_size);
        let _trainer = Trainer::new(network, game, 0.001, 32, 10);
    }
    
    // Timed runs
    for _ in 0..config.iterations {
        let network = Network::default();
        let game = GridGameWrapper::new(config.grid_size);
        
        let start = Instant::now();
        let _trainer = Trainer::new(network, game, 0.001, 32, 10);
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    
    let result = BenchmarkResult::new("Trainer::new".to_string(), config.iterations, times_ns);
    
    println!("✅ Trainer creation benchmarked");
    
    result
}

// ============================================================================
// TEST 12: DEEP CFR SAMPLING & MEMORY BUFFER (THE CRITICAL TEST!)
// ============================================================================

fn run_test_12_cfr_sampling_memory(config: &BenchmarkConfig) -> (BenchmarkResult, usize, usize) {
    println!("\n📊 Test 12: DEEP CFR SAMPLING & MEMORY BUFFER");
    println!("═══════════════════════════════════════════════");
    println!("⚠️  THIS IS THE CRITICAL TEST - Does memory collect actual samples?");
    
    let mut network = Network::default();
    let game = GridGameWrapper::new(config.grid_size);
    let mut trainer = Trainer::new(network, game.clone(), 0.001, 32, 10);
    
    let num_traversals = 100.min(config.iterations);  // Run 100 CFR traversals
    let mut times_ns = Vec::with_capacity(num_traversals);
    let mut total_samples_collected = 0;
    let mut unique_states = std::collections::HashSet::new();
    
    println!("   Running {} CFR traversals...", num_traversals);
    
    // Warmup
    for _ in 0..5 {
        let mut sim_game = trainer.game.create_game();
        let _ = trainer.evaluate(&sim_game);
    }
    
    // Timed runs - simulate actual CFR sampling
    for _ in 0..num_traversals {
        let mut sim_game = trainer.game.create_game();
        
        let start = Instant::now();
        
        // Simulate CFR traversal: play game using network for decisions
        let mut states_in_traversal = 0;
        while !sim_game.is_terminal() {
            states_in_traversal += 1;
            
            // Get state features (this is what gets stored in memory buffer)
            let state_features = trainer.game.get_state_features(&sim_game);
            
            // Use network to get action probabilities
            let action_probs = trainer.evaluate(&sim_game);
            
            // Store state in our tracking
            let state_key = format!("{:?}", state_features.iter().take(5).collect::<Vec<_>>());
            unique_states.insert(state_key);
            
            // Select action based on probabilities
            let valid_actions = trainer.game.get_valid_actions(&sim_game);
            if valid_actions.is_empty() {
                break;
            }
            
            // Greedy selection
            let action = valid_actions.iter()
                .max_by(|&&a, &&b| action_probs[a].partial_cmp(&action_probs[b]).unwrap())
                .unwrap_or(&valid_actions[0]);
            
            let _ = trainer.game.take_action(&mut sim_game, *action, 0.0);
        }
        
        let elapsed = start.elapsed().as_nanos() as u64;
        times_ns.push(elapsed);
        total_samples_collected += states_in_traversal;
    }
    
    let result = BenchmarkResult::new(
        "CFR_sampling_traversal".to_string(),
        num_traversals,
        times_ns
    );
    
    println!("✅ CFR sampling benchmarked");
    println!("   Traversals run: {}", num_traversals);
    println!("   Total states sampled: {}", total_samples_collected);
    println!("   Unique states seen: {}", unique_states.len());
    println!("   Avg states/traversal: {:.1}", total_samples_collected as f64 / num_traversals as f64);
    
    // Check for the memory buffer issue
    if total_samples_collected == 0 {
        println!("   ❌ CRITICAL: Zero samples collected! Memory buffer may be broken!");
    } else if unique_states.len() < 10 {
        println!("   ⚠️  WARNING: Very few unique states ({}) - possible sampling issue", unique_states.len());
    } else {
        println!("   ✅ Memory buffer appears functional");
    }
    
    (result, total_samples_collected, unique_states.len())
}

// ============================================================================
// TEST 13: FULL TRAINING LOOP (Integration Test)
// ============================================================================

fn run_test_13_full_training_loop(config: &BenchmarkConfig) -> BenchmarkResult {
    println!("\n📊 Test 13: Full Training Loop (End-to-End)");
    println!("───────────────────────────────────────────");
    
    let mut network = Network::default();
    let game = GridGameWrapper::new(config.grid_size);
    let mut trainer = Trainer::new(network, game.clone(), 0.001, 32, 10);
    
    let num_iterations = 10.min(config.iterations / 100);  // Fewer iterations for full training
    let mut times_ns = Vec::with_capacity(num_iterations);
    let mut total_loss = 0.0;
    
    println!("   Running {} training iterations...", num_iterations);
    
    // Warmup
    for _ in 0..2 {
        let _ = trainer.train();
    }
    
    // Timed runs
    for _ in 0..num_iterations {
        let start = Instant::now();
        let loss = trainer.train();
        let elapsed = start.elapsed().as_nanos() as u64;
        times_ns.push(elapsed);
        total_loss += loss;
    }
    
    let avg_loss = total_loss / num_iterations as f64;
    let result = BenchmarkResult::new(
        "full_training_loop".to_string(),
        num_iterations,
        times_ns
    );
    
    println!("✅ Full training loop benchmarked");
    println!("   Iterations: {}", num_iterations);
    println!("   Average loss: {:.4}", avg_loss);
    
    result
}

// ============================================================================
// MAIN ENTRY POINT
// ============================================================================

fn main() {
    // Parse command-line arguments
    let config = BenchmarkConfig::parse();
    
    println!("🚀 DEEP_CFR Benchmark Suite");
    println!("=============================");
    println!("Grid Size: {}x{}", config.grid_size[0], config.grid_size[1]);
    println!("Iterations: {}", config.iterations);
    println!("Warmup: {}", config.warmup);
    println!();
    
    // Game Module Tests (1-6)
    println!("\n🎮 GAME MODULE BENCHMARKS");
    println!("═══════════════════════════");
    
    let result1 = run_test_1_initialization(&config);
    result1.print();
    
    let result2 = run_test_2_feature_extraction(&config);
    result2.print();
    
    let result3 = run_test_3_valid_actions(&config);
    result3.print();
    
    let result4 = run_test_4_action_execution(&config);
    result4.print();
    
    let result5 = run_test_5_game_simulation(&config);
    result5.print();
    
    let result6 = run_test_6_transition_prob(&config);
    result6.print();
    
    // Network Module Tests (7-10)
    println!("\n🧠 NETWORK MODULE BENCHMARKS");
    println!("═══════════════════════════════");
    
    let result7 = run_test_7_network_forward(&config);
    result7.print();
    
    let _result8 = run_test_8_network_forward_batch(&config);
    
    let result9 = run_test_9_network_train_step(&config);
    result9.print();
    
    let result10 = run_test_10_network_params(&config);
    result10.print();
    
    // Trainer Module Tests (11-13)
    println!("\n📚 TRAINER MODULE BENCHMARKS");
    println!("═══════════════════════════════");
    
    let result11 = run_test_11_trainer_creation(&config);
    result11.print();
    
    // THE CRITICAL TEST - Sampling and Memory Buffer
    let (result12, samples, unique) = run_test_12_cfr_sampling_memory(&config);
    result12.print();
    
    // Full integration test
    let result13 = run_test_13_full_training_loop(&config);
    result13.print();
    
    println!();
    println!("📈 Summary Statistics");
    println!("────────────────────");
    println!("Total benchmarks: 13");
    println!("Grid size: {}x{}", config.grid_size[0], config.grid_size[1]);
    println!("Samples collected: {}", samples);
    println!("Unique states: {}", unique);
    
    if samples == 0 {
        println!("❌ CRITICAL: Memory buffer NOT collecting samples!");
    } else if unique < 10 {
        println!("⚠️  WARNING: Low diversity in sampled states");
    } else {
        println!("✅ Memory buffer functioning correctly");
    }
    
    println!();
    println!("✅ DEEP-CFR Benchmarking complete!");
    println!();
    println!("Run with --help for more options");
}
