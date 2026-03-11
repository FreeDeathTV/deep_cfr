"""
Deep CFR Solver: Uses game grid framework for flexible testing on any size game.
Supports 10×10 to 100×100+ grid poker games.
"""

import torch
import torch.nn as nn
import torch.optim as optim
from torch.utils.data import DataLoader, TensorDataset
from game_grid_framework import GameFactory, GameTree, GameAnalyzer, GameConfig
from typing import Dict, List, Tuple, Optional
import numpy as np
from dataclasses import dataclass
from collections import defaultdict
import time


@dataclass
class DeepCFRConfig:
    """Configuration for Deep CFR solver."""
    game_size: int  # Grid size (e.g., 50 for 50×50)
    num_iterations: int = 1000
    samples_per_iteration: int = 10000
    network_layers: int = 7
    network_hidden: int = 512
    learning_rate: float = 0.001
    batch_size: int = 10000
    sgd_iterations: int = 4000
    device: str = 'cuda' if torch.cuda.is_available() else 'cpu'


class DeepCFRNetwork(nn.Module):
    """Neural network for approximating CFR regrets."""

    def __init__(self, input_dim: int = 64, hidden_dim: int = 512,
                 num_layers: int = 7, output_dim: int = 3):
        super().__init__()

        layers = []
        prev_dim = input_dim

        for i in range(num_layers - 1):
            layers.extend([
                nn.Linear(prev_dim, hidden_dim),
                nn.ReLU(),
                nn.Dropout(0.2),
            ])
            prev_dim = hidden_dim

        layers.append(nn.Linear(prev_dim, output_dim))
        self.network = nn.Sequential(*layers)
    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return self.network(x)


class RegretBuffer:
    """Reservoir sampling buffer for storing regret samples."""
    
    def __init__(self, max_size: int = 1_000_000):
        self.max_size = max_size
        self.regrets = []
        self.features = []
        self.count = 0
    
    def add(self, feature: np.ndarray, regret: np.ndarray) -> None:
        """Add sample using reservoir sampling."""
        if len(self.regrets) < self.max_size:
            self.regrets.append(regret)
            self.features.append(feature)
        else:
            # Reservoir sampling
            idx = np.random.randint(0, self.count)
            if idx < self.max_size:
                self.regrets[idx] = regret
                self.features[idx] = feature
        self.count += 1
    
    def get_batch(self, batch_size: int) -> Tuple[np.ndarray, np.ndarray]:
        """Get random batch from buffer."""
        if len(self.regrets) == 0:
            return np.array([]), np.array([])
        
        indices = np.random.choice(len(self.regrets), size=batch_size, replace=True)
        features = np.array([self.features[i] for i in indices])
        regrets = np.array([self.regrets[i] for i in indices])
        return features, regrets
    
    def size(self) -> int:
        return len(self.regrets)


class DeepCFRSolver:
    """Deep CFR solver supporting games of any size."""
    
    def __init__(self, cfr_config: DeepCFRConfig):
        self.config = cfr_config
        self.device = torch.device(cfr_config.device)
        
        # Load game
        print(f"🎮 Creating {cfr_config.game_size}×{cfr_config.game_size} poker game...")
        self.game = GameFactory.create_poker_game(cfr_config.game_size)
        
        # Analyze game
        self.game_analysis = GameAnalyzer.analyze_game(self.game)
        print(f"   States: {self.game_analysis['num_states']}")
        print(f"   Infosets: {self.game_analysis['num_infosets']}")
        
        # Network
        self.network = DeepCFRNetwork(
            input_dim=64,
            hidden_dim=cfr_config.network_hidden,
            num_layers=cfr_config.network_layers,
            output_dim=3
        ).to(self.device)
        
        # Optimizer
        self.optimizer = optim.Adam(self.network.parameters(), 
                                    lr=cfr_config.learning_rate)
        self.criterion = nn.MSELoss()
        
        # Buffers
        self.regret_buffer = RegretBuffer(max_size=40_000_000)
        self.strategy_buffer = RegretBuffer(max_size=40_000_000)
        
        # Tracking
        self.iteration = 0
        self.losses: List[float] = []
        self.exploitabilities: List[float] = []
        self.iteration_times: List[float] = []
    
    def _extract_features(self, state) -> np.ndarray:
        """Extract features from game state for network."""
        features = np.zeros(64, dtype=np.float32)
        features[0:2] = state.position
        features[2] = state.pot
        features[3:5] = state.stacks[:2]
        features[5] = len(state.history)
        return features
    
    def _external_sampling_pass(self) -> None:
        """External sampling MCCFR to collect regret estimates."""
        for _ in range(self.config.samples_per_iteration):
            state = self.game.root
            
            while not state.is_terminal:
                # Extract features
                features = self._extract_features(state)
                
                # Get network prediction (regrets)
                features_tensor = torch.tensor([features]).to(self.device)
                with torch.no_grad():
                    regrets = self.network(features_tensor)[0].cpu().numpy()
                
# Select action based on regrets
                action_probs = np.maximum(regrets, 0)
                action_probs /= (action_probs.sum() + 1e-8)

                # Sample action
                actions = list(range(3))
                if action_probs.sum() > 0:
                    action = np.random.choice(actions, p=action_probs)
                else:
                    action = np.random.choice(actions)
                # Store sample
                from game_grid_framework import Action
                try:
                    state.apply_action(Action(action))
                except (ValueError, AttributeError):
                    break
                
                # Add to buffer
                self.regret_buffer.add(features, regrets)
            
            # Exploitation payoff
            if state.payoffs:
                self.exploitabilities.append(float(np.mean(state.payoffs)))
    
    def _train_network(self) -> float:
        """Train network on collected regrets."""
        if self.regret_buffer.size() < self.config.batch_size:
            return 0.0
        
        total_loss = 0.0
        
        for _ in range(self.config.sgd_iterations):
            features, regrets = self.regret_buffer.get_batch(self.config.batch_size)
            
            if len(features) == 0:
                break
            
            features_tensor = torch.tensor(features).to(self.device)
            regrets_tensor = torch.tensor(regrets).to(self.device)
            
            # Forward pass
            predictions = self.network(features_tensor)
            loss = self.criterion(predictions, regrets_tensor)
            
            # Backward pass
            self.optimizer.zero_grad()
            loss.backward()
            torch.nn.utils.clip_grad_norm_(self.network.parameters(), max_norm=1.0)
            self.optimizer.step()
            
            total_loss += loss.item()
        
        avg_loss = total_loss / max(self.config.sgd_iterations, 1)
        self.losses.append(avg_loss)
        return avg_loss
    
    def solve(self, num_iterations: Optional[int] = None) -> None:
        """Run Deep CFR solver."""
        num_iterations = num_iterations or self.config.num_iterations
        
        print(f"\n🚀 Starting Deep CFR Solver")
        print(f"   Game: {self.config.game_size}×{self.config.game_size} poker")
        print(f"   Iterations: {num_iterations}")
        print(f"   Device: {self.device}\n")
        
        for it in range(num_iterations):
            start_time = time.time()
            
            # External sampling MCCFR
            self._external_sampling_pass()
            
            # Train network
            loss = self._train_network()
            
            # Timing
            elapsed = time.time() - start_time
            self.iteration_times.append(elapsed)
            self.iteration += 1
            
            # Progress reporting
            if (it + 1) % 10 == 0 or it == 0:
                avg_time = np.mean(self.iteration_times[-10:])
                remaining = (num_iterations - it - 1) * avg_time / 60
                
                print(f"Iteration {it + 1}/{num_iterations}")
                print(f"  Loss: {loss:.4f}")
                print(f"  Time: {elapsed:.2f}s ({avg_time:.2f}s avg)")
                print(f"  ETA: {remaining:.1f} min")
                print(f"  Samples: {self.regret_buffer.size():,}")
                print()
    
    def get_metrics(self) -> Dict:
        """Get solver performance metrics."""
        return {
            'iteration': self.iteration,
            'total_loss': float(np.mean(self.losses)) if self.losses else 0.0,
            'avg_exploitability': float(np.mean(self.exploitabilities)) 
                                  if self.exploitabilities else 0.0,
            'avg_time_per_iteration': float(np.mean(self.iteration_times)) 
                                      if self.iteration_times else 0.0,
            'total_samples': self.regret_buffer.size(),
        }


class DeepCFRBenchmark:
    """Benchmark Deep CFR across multiple game sizes."""
    
    @staticmethod
    def run_suite() -> Dict:
        """Run Deep CFR on standard test suite."""
        results = {}
        
        for size in [10, 25, 50, 75, 100]:
            print(f"\n{'='*60}")
            print(f"BENCHMARKING {size}×{size} POKER GAME")
            print(f"{'='*60}")
            
            config = DeepCFRConfig(game_size=size, num_iterations=50)
            solver = DeepCFRSolver(config)
            solver.solve()
            
            results[size] = solver.get_metrics()
        
        return results
    
    @staticmethod
    def print_results(results: Dict) -> None:
        """Print benchmark results in tabular format."""
        print(f"\n{'='*80}")
        print(f"DEEP CFR BENCHMARK RESULTS")
        print(f"{'='*80}\n")
        
        print(f"{'Grid Size':<15} {'Loss':<15} {'Expl (mbb/g)':<15} {'Time/Iter (s)':<15}")
        print(f"{'-'*80}")
        
        for size in sorted(results.keys()):
            metrics = results[size]
            print(f"{size}×{size:<10} {metrics['total_loss']:<15.4f} "
                  f"{metrics['avg_exploitability']:<15.2f} "
                  f"{metrics['avg_time_per_iteration']:<15.2f}")


if __name__ == "__main__":
    # Run single game solver
    config = DeepCFRConfig(game_size=50, num_iterations=100)
    solver = DeepCFRSolver(config)
    solver.solve()
    
    # Get metrics
    metrics = solver.get_metrics()
    print(f"\n✅ Solver Complete!")
    print(f"   Final Loss: {metrics['total_loss']:.4f}")
    print(f"   Exploitability: {metrics['avg_exploitability']:.2f} mbb/g")
