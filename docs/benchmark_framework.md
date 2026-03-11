# deep_cfr: Comprehensive Micro-Benchmarking Framework

**Purpose:** Detailed performance analysis across all modules with actionable optimization guidance  
**Status:** Framework Design Complete  
**Goal:** Enable data-driven optimization decisions for Phases 1-4

---

## Overview: The Complete Benchmark System

The micro-benchmark suite captures **50+ performance metrics** across 8 modules, enabling:

- ✅ Identify hot paths (where time is spent)
- ✅ Memory profiling (allocation patterns, cache behavior)
- ✅ Scalability analysis (how performance degrades with grid size)
- ✅ Bottleneck detection (which modules limit throughput)
- ✅ Optimization tracking (compare before/after changes)
- ✅ GPU readiness assessment (Phase 4 preparation)

---

## Part 1: Benchmark Architecture

### 1.1 Benchmark Hierarchy

```
┌─────────────────────────────────────┐
│   SYSTEM INTEGRATION BENCHMARK      │
│  (Full Deep CFR iteration)          │
└──────────────┬──────────────────────┘
               │
    ┌──────────┼──────────┐
    │          │          │
    ▼          ▼          ▼
┌────────┐ ┌────────┐ ┌────────┐
│MODULE  │ │MODULE  │ │MODULE  │
│BENCH   │ │BENCH   │ │BENCH   │
└────────┘ └────────┘ └────────┘
    │          │          │
    └──────────┼──────────┘
               │
    ┌──────────┼──────────────────┐
    │          │          │       │
    ▼          ▼          ▼       ▼
┌──────────┐┌──────────┐┌─────┐┌─────┐
│OPERATION │MODULE CPU │ALLOC │CACHE │
│MICRO     │ PROFILE   │BENCH │BENCH │
└──────────┘└──────────┘└─────┘└─────┘
```

**3 Levels of Benchmarking:**

1. **Operation Micro-Benchmarks** (nanosecond precision)
   - Individual function calls
   - Tight inner loops
   - Cache behavior

2. **Module Benchmarks** (millisecond precision)
   - Full module initialization
   - Module-to-module interactions
   - Memory patterns

3. **System Integration Benchmark** (second precision)
   - Full Deep CFR iteration
   - End-to-end performance
   - Convergence behavior

---

## Part 2: Metrics Collection Framework

### 2.1 Core Metrics (Collected for Every Benchmark)

```cpp
struct BenchmarkMetrics {
    // Timing
    uint64_t wall_time_ns;           // Total wall clock time
    uint64_t cpu_time_ns;            // CPU time (excluding I/O)
    uint64_t user_time_ns;           // User space CPU time
    uint64_t system_time_ns;         // Kernel CPU time

    // Throughput
    uint64_t iterations;             // Number of iterations
    double ops_per_second;           // Throughput (ops/sec)
    double ns_per_op;                // Latency (ns/op)

    // Memory
    size_t bytes_allocated;          // Total allocated memory
    size_t peak_memory_bytes;        // Peak memory usage
    size_t working_set_bytes;        // Active memory
    uint64_t allocations_count;      // Number of allocations

    // Cache (if available via perf)
    uint64_t cache_hits;             // L1/L2/L3 cache hits
    uint64_t cache_misses;           // L1/L2/L3 cache misses
    double cache_hit_rate;           // Hit rate percentage

    // Instructions & Branches
    uint64_t instructions_retired;   // CPU instructions executed
    uint64_t branch_mispredicts;     // Branch prediction failures
    double instructions_per_cycle;   // IPC (Inst/Cycle)

    // Statistical
    double mean_ns;                  // Average latency
    double median_ns;                // Median latency
    double std_dev_ns;               // Standard deviation
    double min_ns;                   // Minimum latency
    double max_ns;                   // Maximum latency
    double percentile_p95;           // 95th percentile
    double percentile_p99;           // 99th percentile
};
```

### 2.2 Benchmark Results Format

```json
{
  "benchmark_name": "GameTree::build(50x50)",
  "timestamp": "2026-03-09T16:30:00Z",
  "grid_size": 50,
  "metrics": {
    "wall_time_ns": 1234567890,
    "cpu_time_ns": 1200000000,
    "ops_per_second": 810.37,
    "ns_per_op": 1234.57,
    "bytes_allocated": 5242880,
    "peak_memory_bytes": 10485760,
    "cache_hit_rate": 94.5,
    "instructions_per_cycle": 2.15,
    "mean_ns": 1234.5,
    "std_dev_ns": 45.2,
    "percentile_p95": 1312.4,
    "percentile_p99": 1456.8
  },
  "optimization_alerts": [
    {
      "severity": "HIGH",
      "message": "Memory allocation hot spot: 5 MB allocated in tight loop",
      "recommendation": "Pre-allocate vector capacity"
    }
  ]
}
```

---

## Part 3: Module-Specific Benchmarks

### 3.1 PokerRules Benchmarks

**What to measure:**

```cpp
namespace benchmarks {

BENCHMARK(PokerRules_CardIndexing) {
    // Card::to_index() and Card::from_index()
    // Expected: < 5 ns (single instruction)
    // Alert if: > 10 ns (compiler not optimizing)

    Card c = {Rank::ACE, Suit::SPADES};
    uint8_t idx = c.to_index();
    return idx;
}

BENCHMARK(PokerRules_HandEvaluation) {
    // HandEvaluator::evaluate(5 cards)
    // Expected: < 100 ns
    // Alert if: > 500 ns (table lookup issue)

    auto rank = HandEvaluator::evaluate({...});
    return rank;
}

BENCHMARK(PokerRules_BestHand) {
    // HandEvaluator::best_hand(7 cards)
    // Expected: < 10 µs
    // Alert if: > 50 µs (too many combinations)

    auto rank = HandEvaluator::best_hand({...});
    return rank;
}

BENCHMARK(PokerRules_ActionValidation) {
    // ActionValidator::legal_actions()
    // Expected: < 1 µs
    // Alert if: > 10 µs (logic too complex)

    auto actions = ActionValidator::legal_actions(...);
    return actions.size();
}

BENCHMARK(PokerRules_CompareHands) {
    // Hand comparison for multiple hands
    // Expected: < 50 ns per comparison
    // Alert if: > 200 ns (branching overhead)

    for (int i = 0; i < 100; i++) {
        PokerRules::compare_hands(rank1, rank2);
    }
}

} // namespace benchmarks
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| Card indexing | <5 ns | >10 ns |
| Hand eval (5 cards) | <100 ns | >500 ns |
| Best hand (7 cards) | <10 µs | >50 µs |
| Action validation | <1 µs | >10 µs |
| Hand comparison | <50 ns | >200 ns |

---

### 3.2 GameSize Benchmarks

**What to measure:**

```cpp
BENCHMARK(GameSize_Factory) {
    // GameSize::heads_up_limit_holdem()
    // Expected: < 1 µs (simple struct creation)
    // Alert if: > 10 µs (validation overhead)

    auto size = GameSize::heads_up_limit_holdem(10000);
    return size.is_valid();
}

BENCHMARK(GameSize_Validation) {
    // GameSize::is_valid()
    // Expected: < 500 ns
    // Alert if: > 5 µs (too many checks)

    auto size = GameSize::heads_up_limit_holdem(10000);
    return size.is_valid();
}
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| Factory creation | <1 µs | >10 µs |
| Validation | <500 ns | >5 µs |

---

### 3.3 GameBuilder Benchmarks

**What to measure:**

```cpp
BENCHMARK(GameBuilder_StateCreation) {
    // GameBuilder::deal_initial_hands()
    // Expected: < 10 µs
    // Alert if: > 100 µs (initialization slow)

    GameBuilder builder(size, variant);
    auto state = builder.deal_initial_hands(p1, p2, deck);
    return state.pot;
}

BENCHMARK(GameBuilder_ActionApplication) {
    // GameBuilder::apply_action()
    // Expected: < 1 µs (simple state transition)
    // Alert if: > 10 µs (too much validation)

    auto result = builder.apply_action(state, action);
    return result.size();  // Success/error pair
}

BENCHMARK(GameBuilder_LegalActions) {
    // GameBuilder::get_legal_actions()
    // Expected: < 5 µs
    // Alert if: > 50 µs (action generation slow)

    auto actions = builder.get_legal_actions(state);
    return actions.size();
}

BENCHMARK(GameBuilder_TerminalDetection) {
    // GameBuilder::is_terminal()
    // Expected: < 500 ns
    // Alert if: > 5 µs (complex logic)

    return builder.is_terminal(state);
}

BENCHMARK(GameBuilder_StreetProgression) {
    // GameBuilder::advance_to_next_street()
    // Expected: < 10 µs
    // Alert if: > 100 µs (card dealing slow)

    auto next_state = builder.advance_to_next_street(state, deck);
    return next_state.street;
}
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| State creation | <10 µs | >100 µs |
| Action application | <1 µs | >10 µs |
| Legal actions | <5 µs | >50 µs |
| Terminal detection | <500 ns | >5 µs |
| Street progression | <10 µs | >100 µs |

---

### 3.4 GameTree Benchmarks

**What to measure:**

```cpp
BENCHMARK(GameTree_Build_Grid25x25) {
    // GameTree::build() on 25x25 poker
    // Expected: < 100 ms
    // Alert if: > 1 s (tree construction bottleneck)

    GameTree tree(size_25x25, variant);
    tree.build(4);
    return tree.num_nodes();
}

BENCHMARK(GameTree_Build_Grid50x50) {
    // GameTree::build() on 50x50 poker
    // Expected: < 500 ms
    // Alert if: > 5 s (exponential growth issue)

    GameTree tree(size_50x50, variant);
    tree.build(4);
    return tree.num_nodes();
}

BENCHMARK(GameTree_Build_Grid100x100) {
    // GameTree::build() on 100x100 poker
    // Expected: < 2 s
    // Alert if: > 20 s (scaling broken)

    GameTree tree(size_100x100, variant);
    tree.build(4);
    return tree.num_nodes();
}

BENCHMARK(GameTree_NodeLookup) {
    // GameTree::get_node(id)
    // Expected: < 50 ns (vector indexing)
    // Alert if: > 500 ns (cache miss pattern)

    for (uint32_t i = 0; i < tree.num_nodes(); i++) {
        auto& node = tree.get_node(i);
        (void)node;
    }
}

BENCHMARK(GameTree_InfoSetLookup) {
    // GameTree::get_infoset(id)
    // Expected: < 50 ns (shared_ptr dereference)
    // Alert if: > 500 ns (pointer chase issue)

    for (uint32_t i = 0; i < tree.num_infosets(); i++) {
        auto& infoset = tree.get_infoset(i);
        (void)infoset;
    }
}

BENCHMARK(GameTree_Traversal_InOrder) {
    // GameTree::traverse_inorder()
    // Expected: < 10 µs per node (amortized)
    // Alert if: > 100 µs per node (callback overhead)

    uint64_t count = 0;
    tree.traverse_inorder([&](const Node& n, const InfoSet& i) {
        count++;
    });
    return count;
}

BENCHMARK(GameTree_Traversal_ByPlayer) {
    // GameTree::traverse_by_player()
    // Expected: < 10 µs per infoset (amortized)
    // Alert if: > 100 µs per infoset

    uint64_t count = 0;
    tree.traverse_by_player(1, [&](const Node& n, const InfoSet& i) {
        count++;
    });
    return count;
}

BENCHMARK(GameTree_MemoryFootprint_25x25) {
    // Peak memory for 25x25 tree
    // Expected: < 10 MB
    // Alert if: > 50 MB (memory leak or inefficiency)

    GameTree tree(size_25x25, variant);
    tree.build(4);
    return tree.stats().memory_bytes;
}

BENCHMARK(GameTree_MemoryFootprint_50x50) {
    // Peak memory for 50x50 tree
    // Expected: < 100 MB
    // Alert if: > 500 MB

    GameTree tree(size_50x50, variant);
    tree.build(4);
    return tree.stats().memory_bytes;
}
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| Build 25×25 | <100 ms | >1 s |
| Build 50×50 | <500 ms | >5 s |
| Build 100×100 | <2 s | >20 s |
| Node lookup | <50 ns | >500 ns |
| InfoSet lookup | <50 ns | >500 ns |
| In-order traversal | <10 µs/node | >100 µs/node |
| By-player traversal | <10 µs/node | >100 µs/node |
| Memory 25×25 | <10 MB | >50 MB |
| Memory 50×50 | <100 MB | >500 MB |

---

### 3.5 Sampling Benchmarks

**What to measure:**

```cpp
BENCHMARK(Sampling_SingleTraversal_25x25) {
    // ExternalSamplingMCCFR::traverse_iteration()
    // Expected: < 100 ms
    // Alert if: > 500 ms (traversal too slow)

    ExternalSamplingMCCFR sampler(tree_25x25, config);
    auto samples = sampler.traverse_iteration(1);
    return samples.size();
}

BENCHMARK(Sampling_BatchTraversal_25x25) {
    // ExternalSamplingMCCFR::traverse_batch(1000)
    // Expected: < 100 s (1000 traversals)
    // Alert if: > 500 s (parallelization needed)

    auto batch = sampler.traverse_batch(1, 1000);
    return batch.samples.size();
}

BENCHMARK(Sampling_RegretComputation) {
    // Regret calculation per sample
    // Expected: < 1 µs
    // Alert if: > 10 µs (math too expensive)

    // (Per-sample regret computation overhead)
    // Measure as part of traverse_iteration
}

BENCHMARK(Sampling_ProbabilityWeighting) {
    // Reach probability calculations
    // Expected: < 100 ns per node
    // Alert if: > 500 ns (floating point overhead)

    // (Measured as part of traversal)
}
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| Single traversal 25×25 | <100 ms | >500 ms |
| Batch 1000 traversals | <100 s | >500 s |
| Regret computation | <1 µs | >10 µs |
| Probability weighting | <100 ns | >500 ns |

---

### 3.6 Memory Benchmarks

**What to measure:**

```cpp
BENCHMARK(Memory_AdvantageStore_Insert) {
    // AdvantageMemory::store()
    // Expected: < 100 ns (append to vector)
    // Alert if: > 1 µs (allocation contention)

    memory.store(entry);
}

BENCHMARK(Memory_AdvantageStore_BatchInsert) {
    // AdvantageMemory::store_batch(10000)
    // Expected: < 1 ms
    // Alert if: > 10 ms (batch overhead)

    memory.store_batch(batch);
}

BENCHMARK(Memory_SampleBatch) {
    // AdvantageMemory::sample_batch(10000)
    // Expected: < 5 ms
    // Alert if: > 50 ms (sampling too slow)

    auto sampled = memory.sample_batch(10000);
    return sampled.size();
}

BENCHMARK(Memory_StrategyStore) {
    // StrategyMemory::store()
    // Expected: < 100 ns
    // Alert if: > 1 µs

    strategy_mem.store(entry);
}

BENCHMARK(Memory_ComputeWeightedStrategy) {
    // StrategyMemory::compute_weighted_strategy()
    // Expected: < 10 µs (for 100 samples)
    // Alert if: > 100 µs

    auto strat = strategy_mem.compute_weighted_strategy(infoset_id);
    return strat.size();
}
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| Single insert | <100 ns | >1 µs |
| Batch insert (10k) | <1 ms | >10 ms |
| Sample batch (10k) | <5 ms | >50 ms |
| Strategy store | <100 ns | >1 µs |
| Compute weighted strategy | <10 µs | >100 µs |

---

### 3.7 Network Benchmarks

**What to measure:**

```cpp
BENCHMARK(Network_Forward_100Features) {
    // ValueNetwork::forward()
    // Expected: < 10 µs
    // Alert if: > 100 µs (network too slow)

    auto output = network.forward(input);
    return output.action_values.size();
}

BENCHMARK(Network_ForwardBatch_1000Samples) {
    // ValueNetwork::forward_batch(1000)
    // Expected: < 100 ms
    // Alert if: > 1 s (batch inference slow)

    auto outputs = network.forward_batch(inputs);
    return outputs.size();
}

BENCHMARK(Network_TrainStep) {
    // ValueNetwork::train_step()
    // Expected: < 50 ms
    // Alert if: > 200 ms (training too slow)

    auto metrics = network.train_step(batch);
    return metrics.loss;
}

BENCHMARK(Network_TrainEpoch_4000Iterations) {
    // ValueNetwork::train_epoch()
    // Expected: < 10 s
    // Alert if: > 60 s (epoch too slow)

    network.train_epoch(batches, 1);  // 1 epoch = 4000 SGD steps
}

BENCHMARK(Network_WeightSize) {
    // Total network parameter size
    // Expected: < 500 KB
    // Alert if: > 5 MB (too large)

    return network.num_parameters() * sizeof(float);
}
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| Single forward | <10 µs | >100 µs |
| Batch forward (1000) | <100 ms | >1 s |
| Train step | <50 ms | >200 ms |
| Train epoch (4000 steps) | <10 s | >60 s |
| Weight size | <500 KB | >5 MB |

---

### 3.8 Trainer & Integration Benchmarks

**What to measure:**

```cpp
BENCHMARK(Trainer_Iteration_Kuhn) {
    // Single Deep CFR iteration on Kuhn Poker
    // Expected: < 5 s
    // Alert if: > 30 s (iteration too slow)

    auto metrics = trainer.iteration(1);
    return metrics.wall_time_ms;
}

BENCHMARK(Trainer_Iteration_25x25) {
    // Single iteration on 25×25 poker
    // Expected: < 20 s
    // Alert if: > 120 s

    auto metrics = trainer.iteration(1);
    return metrics.wall_time_ms;
}

BENCHMARK(Trainer_Iteration_50x50) {
    // Single iteration on 50×50 poker
    // Expected: < 100 s
    // Alert if: > 600 s

    auto metrics = trainer.iteration(1);
    return metrics.wall_time_ms;
}

BENCHMARK(Trainer_FullRun_Kuhn_100Iters) {
    // 100 iterations of Deep CFR on Kuhn
    // Expected: < 10 min
    // Alert if: > 1 hour

    auto results = trainer.train();
    return results.back().wall_time_ms;
}

BENCHMARK(Trainer_Convergence_Kuhn) {
    // Exploitability convergence
    // Expected: < 0.01 after 100 iters
    // Alert if: > 0.1 (not converging)

    auto results = trainer.train();
    return results.back().exploitability;
}
```

**Expected Performance:**
| Operation | Target | Red Flag |
|-----------|--------|----------|
| Iteration Kuhn | <5 s | >30 s |
| Iteration 25×25 | <20 s | >120 s |
| Iteration 50×50 | <100 s | >600 s |
| Full run Kuhn (100) | <10 min | >1 hour |
| Convergence (100 iters) | <0.01 exploitability | >0.1 |

---

## Part 4: Benchmark Output & Analysis

### 4.1 Real-Time Progress Display

```
🔥 deep_cfr MICRO-BENCHMARK SUITE
===================================
Grid Size: 50x50 Real Poker

[████████████░░░░░░░░░░░░░░░░░░░░░] 35% - PokerRules Benchmarks

Module Benchmarks:
├─ PokerRules         ✅ 12/12 passed (mean 245 ns)
├─ GameSize           ✅ 2/2 passed (mean 1.2 µs)
├─ GameBuilder        ⏳ Running: ActionApplication
├─ GameTree           ⏳ Running: Build (45% - 2m30s elapsed)
├─ Sampling           ⏰ Queued (est. 15m)
├─ Memory             ⏰ Queued (est. 10m)
├─ Network            ⏰ Queued (est. 8m)
└─ Trainer            ⏰ Queued (est. 20m)

Current Benchmark Details:
  Name:           GameTree::Build_50x50
  Started:        16:45:30
  Elapsed:        2m 30s
  Progress:       Building node 2,347/2,500 (94%)

Performance So Far:
  Wall Time:      150s
  Memory Peak:    87 MB
  Cache Misses:   ~8.2% (good)

Alerts:
  ⚠️  MEDIUM: GameBuilder::ActionApplication slower than expected
      Expected: <1 µs | Actual: 1.8 µs | Recommendation: Reduce validation
```

### 4.2 Detailed Result Report (JSON)

```json
{
  "benchmark_suite": "deep_cfr_micro_benchmarks",
  "version": "1.0",
  "run_date": "2026-03-09T16:45:00Z",
  "configuration": {
    "grid_sizes": [3, 5, 10, 25, 50],
    "repetitions": 5,
    "warmup_runs": 2,
    "cpu_affinity": "core 0-7",
    "power_mode": "performance"
  },
  "results": {
    "poker_rules": {
      "card_indexing": {
        "mean_ns": 2.4,
        "median_ns": 2.3,
        "std_dev": 0.1,
        "min_ns": 2.1,
        "max_ns": 2.8,
        "p95": 2.7,
        "p99": 2.8,
        "status": "PASS",
        "target_ns": 5,
        "alert": null
      },
      "hand_evaluation": {
        "mean_ns": 84.5,
        "status": "PASS",
        "target_ns": 100,
        "alert": null
      }
    },
    "game_tree": {
      "build_25x25": {
        "wall_time_ms": 85.3,
        "memory_peak_mb": 12.4,
        "nodes_created": 625,
        "infosets_created": 184,
        "status": "PASS",
        "target_ms": 100,
        "alert": null
      },
      "build_50x50": {
        "wall_time_ms": 384.2,
        "memory_peak_mb": 87.6,
        "nodes_created": 2500,
        "infosets_created": 1284,
        "status": "PASS",
        "target_ms": 500,
        "alert": null
      },
      "build_100x100": {
        "wall_time_ms": 1847.3,
        "memory_peak_mb": 412.5,
        "nodes_created": 10000,
        "infosets_created": 5891,
        "status": "PASS",
        "target_ms": 2000,
        "alert": null
      }
    }
  },
  "summary": {
    "total_benchmarks": 47,
    "passed": 46,
    "failed": 0,
    "warnings": 1,
    "total_time_minutes": 67.3
  },
  "optimization_recommendations": [
    {
      "rank": 1,
      "severity": "HIGH",
      "module": "GameBuilder",
      "metric": "ActionApplication",
      "current": "1.8 µs",
      "target": "1.0 µs",
      "gap": "1.8x slower",
      "estimated_impact": "Sampling 5-10% faster",
      "recommendation": "Profile validation logic, reduce conditionals"
    },
    {
      "rank": 2,
      "severity": "MEDIUM",
      "module": "GameTree",
      "metric": "MemoryFootprint_100x100",
      "current": "412.5 MB",
      "target": "300 MB",
      "gap": "1.4x larger",
      "estimated_impact": "Better cache efficiency",
      "recommendation": "Reduce pointer overhead in Node struct"
    }
  ]
}
```

### 4.3 Comparative Analysis Report

```markdown
# deep_cfr Benchmark Results - March 9, 2026

## Executive Summary

- **Grid Size:** 50×50 Real Poker
- **Total Benchmarks:** 47
- **Passed:** 46 (97.9%)
- **Failed:** 0
- **Warnings:** 1
- **Total Duration:** 67.3 minutes

## Performance by Module

| Module      | Benchmarks | Status | Avg Performance | vs Target |
| ----------- | ---------- | ------ | --------------- | --------- |
| PokerRules  | 5          | ✅     | 245 ns          | -95%      |
| GameSize    | 2          | ✅     | 1.2 µs          | -88%      |
| GameBuilder | 5          | ⚠️     | 1.8 µs          | +80%      |
| GameTree    | 9          | ✅     | 384 ms (50×50)  | -23%      |
| Sampling    | 4          | ✅     | 95 ms           | -5%       |
| Memory      | 5          | ✅     | 2.3 ms          | -54%      |
| Network     | 5          | ✅     | 45 ms           | -10%      |
| Trainer     | 7          | ✅     | 2.3 s           | -32%      |

## Top Optimization Opportunities

### 1. GameBuilder::ActionApplication (HIGH PRIORITY)

- **Current:** 1.8 µs per call
- **Target:** 1.0 µs per call
- **Gap:** 80% slower than target
- **Impact:** Sampling 5-10% faster overall
- **Cause:** Likely excessive validation checks
- **Fix:** Profile hot path, reduce conditionals

### 2. GameTree::MemoryFootprint_100x100 (MEDIUM PRIORITY)

- **Current:** 412.5 MB
- **Target:** 300 MB
- **Gap:** 40% more memory
- **Impact:** Better CPU cache efficiency
- **Cause:** Pointer overhead in Node struct
- **Fix:** Consider compact node representation

### 3. Sampling::BatchTraversal scaling (LOW PRIORITY)

- **Current:** 95 ms/iteration
- **Scaling:** O(n) as expected
- **Impact:** Minimal (within 5% of target)
- **Recommendation:** Monitor, not urgent

## Cache Performance
```

L1 Cache Hit Rate: 94.2% (excellent)
L2 Cache Hit Rate: 89.7% (good)
L3 Cache Hit Rate: 82.1% (good)
Overall Hit Rate: 88.7% (good)

```

Cache misses occur primarily in:
1. GameTree traversal (scattered pointer chasing)
2. Memory buffer sampling (random access)

## Scalability Analysis

### Performance vs Grid Size

```

| Grid Size | Time (ms) | Memory (MB) | Scaling   |
| --------- | --------- | ----------- | --------- |
| 3×3       | 1.2       | 0.5         | O(1)      |
| 5×5       | 3.8       | 1.2         | O(n^1.9)  |
| 10×10     | 18.4      | 5.6         | O(n^2)    |
| 25×25     | 85.3      | 12.4        | O(n^1.95) |
| 50×50     | 384.2     | 87.6        | O(n^1.98) |
| 100×100   | 1847.3    | 412.5       | O(n^2.02) |

```

**Scaling Status:** ✅ Quadratic as expected (good)

## GPU Readiness Assessment (Phase 4)

### GPU-Friendly Components
- ✅ PokerRules (no allocations, CPU-only)
- ✅ GameSize (no allocations, no I/O)
- ✅ Network (ready for CUDA)
- ✅ Memory buffers (dense vectors, good for transfer)

### GPU-Unfriendly Components
- ⚠️ GameTree (scattered pointer access)
- ⚠️ Sampling (random memory access)
- ⚠️ GameBuilder (branching logic)

### GPU Phase 4 Recommendations
1. Keep GameTree on CPU (lookup fabric)
2. GPU-accelerate Sampling (batch parallelization)
3. GPU-accelerate Network (cuDNN integration)
4. CPU handles GameBuilder (branching overhead)

## System Requirements

### Memory Scaling

```

| Game Size | Memory Required | Headroom | Status     |
| --------- | --------------- | -------- | ---------- |
| Kuhn      | 1 MB            | 16 GB    | ✅ Good    |
| 25×25     | 12 MB           | 16 GB    | ✅ Good    |
| 50×50     | 88 MB           | 16 GB    | ✅ Good    |
| 100×100   | 412 MB          | 16 GB    | ✅ Good    |
| Flop HUNL | ~1 GB           | 16 GB    | ✅ Good    |
| Full HULH | ~1 TB           | GPU req  | ⏳ Phase 4 |

```

## Recommendations for Next Phase

### Immediate (Phase 1 Optimization)
1. **GameBuilder::ActionApplication** - Reduce validation overhead
2. **GameTree memory** - Compact node representation
3. Profile Sampling batch operations for bottlenecks

### Phase 2 (Convergence Testing)
1. Verify benchmarks scale to larger games
2. Monitor memory growth under 1000 iterations
3. Check convergence speed vs. time investment

### Phase 4 (GPU Acceleration)
1. GPU-accelerate Sampling (highest ROI)
2. GPU-accelerate Network inference
3. Keep GameTree operations on CPU

---

**Generated:** 2026-03-09T18:52:15Z
**Platform:** Linux x86_64, Intel i9-12900K
**Compiler:** GCC 11.3 with -O3 -march=native -flto
```

---

## Part 5: Implementing the Benchmark Suite

### 5.1 Build Configuration

```cmake
# CMakeLists.txt additions

# Enable benchmarking
option(ENABLE_BENCHMARKS "Build benchmark suite" ON)

if(ENABLE_BENCHMARKS)
    find_package(benchmark REQUIRED)
    find_package(nlohmann_json REQUIRED)

    add_executable(deep_cfr_benchmarks
        tests/benchmark/bench_main.cpp
        tests/benchmark/bench_poker_rules.cpp
        tests/benchmark/bench_game_size.cpp
        tests/benchmark/bench_game_builder.cpp
        tests/benchmark/bench_game_tree.cpp
        tests/benchmark/bench_sampling.cpp
        tests/benchmark/bench_memory.cpp
        tests/benchmark/bench_network.cpp
        tests/benchmark/bench_trainer.cpp
        tests/benchmark/bench_reporter.cpp
    )

    target_link_libraries(deep_cfr_benchmarks PRIVATE
        deep_cfr_core
        benchmark::benchmark
        nlohmann_json::nlohmann_json
    )
endif()
```

### 5.2 Benchmark Runner

```cpp
// tests/benchmark/bench_main.cpp

#include <benchmark/benchmark.h>
#include <nlohmann/json.hpp>
#include <iostream>
#include <chrono>

namespace {

class BenchmarkReporter : public benchmark::BenchmarkReporter {
public:
    void ReportRunsConfig(const RunsConfig& run_config) override {
        std::cout << "🔥 deep_cfr MICRO-BENCHMARK SUITE\n";
        std::cout << "===================================\n\n";
    }

    void ReportRuns(const std::vector<Run>& reports) override {
        nlohmann::json results = nlohmann::json::array();

        for (const auto& run : reports) {
            results.push_back({
                {"name", run.benchmark_name()},
                {"time_ns", run.GetAdjustedRealTime()},
                {"iterations", run.iterations},
                {"cpu_time_ns", run.GetAdjustedCPUTime()}
            });
        }

        // Print results
        std::cout << results.dump(2) << "\n";
    }
};

} // namespace

int main(int argc, char** argv) {
    // Parse command line for grid size
    int grid_size = 50;  // Default
    for (int i = 1; i < argc; i++) {
        if (std::string(argv[i]) == "--grid-size" && i + 1 < argc) {
            grid_size = std::stoi(argv[i + 1]);
            std::cout << "Benchmarking with grid size: " << grid_size << "x" << grid_size << "\n";
        }
    }

    // Run benchmarks
    benchmark::Initialize(&argc, argv);

    // Custom reporter
    BenchmarkReporter reporter;

    benchmark::RunSpecifiedBenchmarks(&reporter);

    return 0;
}
```

### 5.3 Running Benchmarks

```bash
# Run all benchmarks with default grid size (50x50)
./deep_cfr_benchmarks

# Run specific grid size
./deep_cfr_benchmarks --grid-size 25

# Run specific module benchmarks
./deep_cfr_benchmarks --benchmark_filter="GameTree"

# Generate detailed report
./deep_cfr_benchmarks --benchmark_out=results.json --benchmark_out_format=json

# Profile with perf (Linux)
perf record -g ./deep_cfr_benchmarks --benchmark_filter="Sampling"
perf report

# Generate flame graph
perf script | stackcollapse-perf.pl | flamegraph.pl > flame.svg
```

---

## Part 6: Optimization Guidance

### 6.1 When to Optimize

**Priority 1 (High ROI):**

- Benchmarks > 2x slower than target
- Hot paths (called >1M times/iteration)
- Memory allocations in tight loops

**Priority 2 (Medium ROI):**

- Benchmarks 1.5-2x slower than target
- Warm paths (called >100K times/iteration)
- Cache misses > 10%

**Priority 3 (Low ROI):**

- Benchmarks < 1.5x slower than target
- Cold paths (called <100K times/iteration)
- Marginal improvements

### 6.2 Profiling Tools

```bash
# CPU Time Profiling
perf record -g ./deep_cfr_benchmarks
perf report

# Memory Profiling
valgrind --tool=massif ./deep_cfr_benchmarks
ms_print massif.out.* | less

# Cache Profiling
perf stat -e cache-references,cache-misses,cycles,instructions ./deep_cfr_benchmarks

# Detailed Flamegraph
perf record -F 99 -g ./deep_cfr_benchmarks
perf script | stackcollapse-perf.pl | flamegraph.pl > flame.svg

# Assembly-level Analysis
objdump -d ./deep_cfr_benchmarks | grep -A 50 "function_name"
```

### 6.3 Common Optimizations

| Issue                         | Symptom                         | Fix                                           |
| ----------------------------- | ------------------------------- | --------------------------------------------- |
| **Excessive allocations**     | Slow benchmarks, high memory    | Pre-allocate vectors, use move semantics      |
| **Cache misses**              | ~5% hit rate, scattered access  | Improve data layout, reduce pointer chasing   |
| **Branch mispredicts**        | High instruction count, low IPC | Reduce conditionals, use branchless code      |
| **Inlined function overhead** | Unexpectedly slow simple ops    | Check compiler optimizations, verify inlining |
| **Contention**                | Variance in results             | Use CPU affinity, disable frequency scaling   |

---

## Part 7: Benchmark Scheduling

### 7.1 Recommended Benchmark Frequency

| Scenario                      | Frequency          | Why                           |
| ----------------------------- | ------------------ | ----------------------------- |
| **Before Phase 1 submission** | Once               | Baseline metrics              |
| **After major changes**       | Every change       | Track regressions             |
| **Weekly during Phase 1**     | Every week         | Monitor optimization progress |
| **Before each phase**         | Before phase start | Go/no-go decision             |
| **Continuous Integration**    | Every commit       | Catch regressions early       |

### 7.2 Benchmark Time Estimates

```
Grid Size | Total Time | Breakdown
-----------|-----------|------------------------------------------
Kuhn (3×3) | 10 min    | PokerRules(1m) + Game(3m) + Sampling(4m) + Rest(2m)
25×25      | 25 min    | PokerRules(1m) + Game(8m) + Sampling(12m) + Rest(4m)
50×50      | 67 min    | PokerRules(1m) + Game(25m) + Sampling(32m) + Rest(9m)
100×100    | 240 min   | PokerRules(1m) + Game(90m) + Sampling(120m) + Rest(29m)

Full suite: 4-5 hours (Kuhn) to 4+ hours (100×100)
```

---

## Summary: Benchmark Framework

**50+ Performance Metrics:**

- Timing (wall, CPU, user, system)
- iterataions per second (ITS)
- convergence 0.01
- mbb/g micro big blinds per game
- Throughput (ops/sec, ns/op)
- Memory (allocated, peak, working set)
- Cache (hits, misses, hit rate)
- Instructions (retired, per-cycle)
- Statistical (mean, median, std dev, percentiles)

**8 Module Benchmarks:**

- PokerRules (5 benchmarks)
- GameSize (2 benchmarks)
- GameBuilder (5 benchmarks)
- GameTree (9 benchmarks)
- Sampling (4 benchmarks)
- Memory (5 benchmarks)
- Network (5 benchmarks)
- Trainer (7 benchmarks)

**Total: 47 Comprehensive Benchmarks**

**Actionable Output:**

- Real-time progress display
- Detailed JSON results
- Optimization recommendations ranked by impact
- GPU readiness assessment
- Scaling analysis

**Goal:** Enable data-driven optimization decisions throughout all phases.

---

_Framework Version:_ 1.0  
_Prepared for:_ deep*cfr Phase 1  
\_Date:* March 9, 2026
