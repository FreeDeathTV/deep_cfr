# Game Grid Framework - Quick Reference

## Overview

The game grid framework lets you build and test CFR solvers on poker games of **any size** (10×10 to 100×100+) without code changes.

---

## Creating Games

### Basic Game Creation
```python
from game_grid_framework import GameFactory

# Create 50×50 poker game
game = GameFactory.create_poker_game(50)

# Create any size
for size in [10, 25, 50, 75, 100]:
    game = GameFactory.create_poker_game(size)
    print(f"Created {size}×{size} game")
```

### Get Benchmark Suite
```python
games = GameFactory.get_benchmark_suite()
# Returns: {'small': 10×10, 'medium': 25×25, 'baseline': 50×50, 'large': 75×75, 'xlarge': 100×100}

for name, game in games.items():
    print(f"{name}: {game.get_num_states()} states")
```

### Custom Configuration
```python
from game_grid_framework import GameFactory

game = GameFactory.create_poker_game(
    grid_size=50,
    num_players=2,
    initial_stack=100.0,
    small_blind=0.5,
    big_blind=1.0,
    board_cards=0,  # 0=preflop, 5=river
    actions_per_state=3,
)
```

---

## Analyzing Games

### Get Game Metrics
```python
from game_grid_framework import GameAnalyzer

analysis = GameAnalyzer.analyze_game(game)
print(f"States: {analysis['num_states']:,}")
print(f"Infosets: {analysis['num_infosets']:,}")
print(f"Grid size: {analysis['grid_size']}")
```

### Compare Multiple Games
```python
games = {
    'small': GameFactory.create_poker_game(25),
    'baseline': GameFactory.create_poker_game(50),
    'large': GameFactory.create_poker_game(75),
}

comparison = GameAnalyzer.compare_games(games)
for name, metrics in comparison.items():
    print(f"{name}: {metrics['num_infosets']:,} infosets")
```

---

## Solving Games

### Run Deep CFR Solver
```python
from deep_cfr_refactored import DeepCFRSolver, DeepCFRConfig

# Configure solver
config = DeepCFRConfig(
    game_size=50,
    num_iterations=100,
    samples_per_iteration=10000,
    learning_rate=0.001,
    device='cuda',  # or 'cpu'
)

# Create and run solver
solver = DeepCFRSolver(config)
solver.solve()

# Get results
metrics = solver.get_metrics()
print(f"Loss: {metrics['total_loss']:.4f}")
print(f"Exploitability: {metrics['avg_exploitability']:.2f} mbb/g")
print(f"Speed: {1/metrics['avg_time_per_iteration']:.1f} it/s")
```

### Solve Multiple Game Sizes
```python
results = {}
for size in [25, 50, 75]:
    config = DeepCFRConfig(game_size=size, num_iterations=50)
    solver = DeepCFRSolver(config)
    solver.solve()
    results[size] = solver.get_metrics()

# Compare results
for size, metrics in results.items():
    print(f"{size}×{size}: Loss={metrics['total_loss']:.4f}, "
          f"Time={metrics['avg_time_per_iteration']:.2f}s/iter")
```

---

## Testing & Benchmarking

### Run Full Test Suite
```python
from test_cfr_suite import CFRTestSuite

# Run all tests
results = CFRTestSuite.run_all_tests()

# Print summary
CFRTestSuite.print_summary(results)
```

### Test Game Creation
```python
from test_cfr_suite import CFRTestSuite

creation_results = CFRTestSuite.test_game_creation([10, 25, 50, 75, 100])
for size, metrics in creation_results.items():
    print(f"{size}×{size}: {metrics['creation_time']:.3f}s, "
          f"{metrics['num_states']:,} states")
```

### Test Network Scaling
```python
from test_cfr_suite import CFRTestSuite

scaling_results = CFRTestSuite.test_network_scaling()
for size, metrics in scaling_results.items():
    print(f"{size}×{size}: {metrics['iter_time']:.2f}s/iter, "
          f"{metrics['network_params']:,} params")
```

### Test Convergence
```python
from test_cfr_suite import CFRTestSuite

conv_results = CFRTestSuite.test_convergence(game_size=50, num_iterations=200)
print(f"Loss: {conv_results['final_loss']:.4f}")
print(f"Exploitability: {conv_results['exploitability']:.2f}")
```

### Test Memory Efficiency
```python
from test_cfr_suite import CFRTestSuite

memory_results = CFRTestSuite.test_memory_efficiency(max_size=100)
for size, metrics in memory_results.items():
    print(f"{size}×{size}: {metrics['estimated_mb']:.1f} MB")
```

### Compare Implementations
```python
from test_cfr_suite import CFRTestSuite

comparison = CFRTestSuite.compare_implementations()
# Compares performance on 25×25, 50×50, 75×75 games
```

---

## Common Workflows

### Workflow 1: Quick Test on Small Game
```python
from game_grid_framework import GameFactory
from deep_cfr_refactored import DeepCFRSolver, DeepCFRConfig

# Small game for fast iteration
game = GameFactory.create_poker_game(10)
config = DeepCFRConfig(game_size=10, num_iterations=20)
solver = DeepCFRSolver(config)
solver.solve()
```

### Workflow 2: Scaling Analysis
```python
from deep_cfr_refactored import DeepCFRConfig, DeepCFRSolver
import matplotlib.pyplot as plt

sizes = [25, 50, 75, 100]
times = []
losses = []

for size in sizes:
    config = DeepCFRConfig(game_size=size, num_iterations=50)
    solver = DeepCFRSolver(config)
    solver.solve()
    metrics = solver.get_metrics()
    
    times.append(metrics['avg_time_per_iteration'])
    losses.append(metrics['total_loss'])

plt.plot(sizes, times, label='Time/Iteration')
plt.plot(sizes, losses, label='Loss')
plt.legend()
plt.show()
```

### Workflow 3: Convergence Comparison
```python
from game_grid_framework import GameFactory
from deep_cfr_refactored import DeepCFRSolver, DeepCFRConfig

game_size = 50
config = DeepCFRConfig(game_size=game_size, num_iterations=200)

solver = DeepCFRSolver(config)
solver.solve()

# Plot convergence
import matplotlib.pyplot as plt
plt.plot(solver.losses, label='Training Loss')
plt.plot(solver.exploitabilities, label='Exploitability')
plt.legend()
plt.xlabel('Iteration')
plt.ylabel('Value')
plt.show()
```

### Workflow 4: Custom Game + Solver
```python
from game_grid_framework import GameConfig, GameTree, GameAnalyzer
from deep_cfr_refactored import DeepCFRSolver, DeepCFRConfig

# Custom game configuration
config = GameConfig(
    grid_size=75,
    num_players=2,
    initial_stack=150,
    small_blind=1.0,
    big_blind=2.0,
    actions_per_state=3,
)

# Create custom game
game = GameTree(config)
analysis = GameAnalyzer.analyze_game(game)
print(f"Created custom game: {analysis['num_infosets']:,} infosets")

# Solve it
solver_config = DeepCFRConfig(game_size=75, num_iterations=100)
solver = DeepCFRSolver(solver_config)
solver.solve()
```

---

## API Reference

### GameFactory

```python
GameFactory.create_poker_game(grid_size: int, **kwargs) -> GameTree
GameFactory.create_test_suite(grid_sizes: List[int]) -> Dict[int, GameTree]
GameFactory.get_benchmark_suite() -> Dict[str, GameTree]
```

### GameAnalyzer

```python
GameAnalyzer.analyze_game(game: GameTree) -> Dict
GameAnalyzer.compare_games(games: Dict[str, GameTree]) -> Dict
```

### DeepCFRSolver

```python
DeepCFRSolver(cfr_config: DeepCFRConfig)
solver.solve(num_iterations: Optional[int] = None) -> None
solver.get_metrics() -> Dict
```

### CFRTestSuite

```python
CFRTestSuite.test_game_creation(sizes: List[int]) -> Dict
CFRTestSuite.test_network_scaling() -> Dict
CFRTestSuite.test_convergence(game_size: int, num_iterations: int) -> Dict
CFRTestSuite.test_memory_efficiency(max_size: int) -> Dict
CFRTestSuite.compare_implementations() -> Dict
CFRTestSuite.run_all_tests() -> Dict
CFRTestSuite.print_summary(results: Dict) -> None
```

---

## Configuration Options

### DeepCFRConfig

```python
DeepCFRConfig(
    game_size: int,              # Grid size (10-100+)
    num_iterations: int = 1000,  # Total iterations
    samples_per_iteration: int = 10000,  # MCCFR samples
    network_layers: int = 7,     # Network depth
    network_hidden: int = 512,   # Hidden units
    learning_rate: float = 0.001,  # Adam LR
    batch_size: int = 10000,     # SGD batch size
    sgd_iterations: int = 4000,  # SGD steps per CFR iter
    device: str = 'cuda',        # 'cuda' or 'cpu'
)
```

### GameConfig

```python
GameConfig(
    grid_size: int,              # N for N×N game
    num_players: int = 2,        # Number of players
    initial_stack: float = 100.0,  # Starting chips
    small_blind: float = 0.5,    # Small blind size
    big_blind: float = 1.0,      # Big blind size
    board_cards: int = 0,        # 0=preflop, 5=river
    actions_per_state: int = 3,  # Fold/Call/Raise
)
```

---

## Performance Tips

1. **Start Small**: Use 10×10 or 25×25 for quick iteration
2. **Use GPU**: `device='cuda'` for 10× speedup
3. **Batch Size**: Larger batches = faster but more memory
4. **Learning Rate**: 0.001 is safe, try 0.0005-0.002
5. **Network Layers**: 5-7 layers usually optimal

---

## Troubleshooting

### Out of Memory
- Reduce `batch_size` in DeepCFRConfig
- Reduce `game_size` in DeepCFRConfig
- Use CPU instead of GPU (slower but less memory)

### Slow Convergence
- Increase `learning_rate` (try 0.002)
- Increase `samples_per_iteration`
- Try smaller game first to debug

### High Loss
- Check that samples are being collected correctly
- Verify network is training (loss should decrease)
- Check learning rate isn't too high

---

**For more details, see PROJECT_ROADMAP_v2.md**
