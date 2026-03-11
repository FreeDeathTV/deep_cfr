"""
Comprehensive Test Suite: Run CFR solvers on any grid size.
Benchmarking, validation, and performance analysis.
"""

import sys
from typing import Dict, List
import numpy as np
from game_grid_framework_fixed import GameFactory, GameAnalyzer
from deep_cfr_refactored import DeepCFRSolver, DeepCFRConfig, DeepCFRBenchmark
import time


class CFRTestSuite:
    """Complete testing framework for CFR solvers."""
    
    @staticmethod
    def test_game_creation(sizes: List[int]) -> Dict:
        """Test game creation for different grid sizes."""
        print("\n" + "="*80)
        print("TEST 1: GAME CREATION AND ANALYSIS")
        print("="*80)
        
        results = {}
        for size in sizes:
            print(f"\nCreating {size}×{size} game...")
            start = time.time()
            game = GameFactory.create_poker_game(size)
            elapsed = time.time() - start
            
            analysis = GameAnalyzer.analyze_game(game)
            results[size] = {
                'creation_time': elapsed,
                'num_states': analysis['num_states'],
                'num_infosets': analysis['num_infosets'],
            }
            
            print(f"  Creation time: {elapsed:.3f}s")
            print(f"  States: {analysis['num_states']:,}")
            print(f"  Infosets: {analysis['num_infosets']:,}")
        
        return results
    
    @staticmethod
    def test_network_scaling() -> Dict:
        """Test network performance on different game sizes."""
        print("\n" + "="*80)
        print("TEST 2: NETWORK SCALING")
        print("="*80)
        
        results = {}
        
        for size in [10, 25, 50, 75, 100]:
            print(f"\nTesting {size}×{size} game...")
            
            config = DeepCFRConfig(game_size=size, num_iterations=1)
            solver = DeepCFRSolver(config)
            
            # Time one iteration
            start = time.time()
            solver.solve(num_iterations=1)
            elapsed = time.time() - start
            
            results[size] = {
                'iter_time': elapsed,
                'network_params': sum(p.numel() for p in solver.network.parameters()),
                'game_size': size,
            }
            
            print(f"  Time per iteration: {elapsed:.2f}s")
            print(f"  Network params: {results[size]['network_params']:,}")
        
        return results
    
    @staticmethod
    def test_convergence(game_size: int = 50, num_iterations: int = 100) -> Dict:
        """Test convergence on a single game size."""
        print("\n" + "="*80)
        print(f"TEST 3: CONVERGENCE ON {game_size}×{game_size} GAME")
        print("="*80)
        
        config = DeepCFRConfig(game_size=game_size, num_iterations=num_iterations)
        solver = DeepCFRSolver(config)
        solver.solve()
        
        metrics = solver.get_metrics()
        return {
            'final_loss': metrics['total_loss'],
            'exploitability': metrics['avg_exploitability'],
            'avg_time': metrics['avg_time_per_iteration'],
            'iterations': metrics['iteration'],
        }
    
    @staticmethod
    def test_memory_efficiency(max_size: int = 100) -> Dict:
        """Test memory usage across game sizes."""
        print("\n" + "="*80)
        print("TEST 4: MEMORY EFFICIENCY")
        print("="*80)
        
        results = {}
        
        for size in [10, 25, 50, 75, max_size]:
            game = GameFactory.create_poker_game(size)
            analysis = GameAnalyzer.analyze_game(game)
            
            # Estimate memory usage
            infosets = analysis['num_infosets']
            features_size = infosets * 64 * 4  # 64 float32s per infoset
            network_size = sum(p.numel() for p in DeepCFRNetwork().parameters()) * 4
            
            total_mb = (features_size + network_size) / 1e6
            
            results[size] = {
                'infosets': infosets,
                'estimated_mb': total_mb,
            }
            
            print(f"{size}×{size}: {total_mb:.1f} MB estimated for {infosets:,} infosets")
        
        return results
    
    @staticmethod
    def compare_implementations() -> Dict:
        """Compare performance across different game sizes."""
        print("\n" + "="*80)
        print("TEST 5: CROSS-GAME PERFORMANCE COMPARISON")
        print("="*80)
        
        results = {}
        
        for size in [25, 50, 75]:
            print(f"\n{size}×{size} Game:")
            config = DeepCFRConfig(game_size=size, num_iterations=50)
            solver = DeepCFRSolver(config)
            solver.solve()
            
            metrics = solver.get_metrics()
            results[size] = metrics
            
            print(f"  Loss: {metrics['total_loss']:.4f}")
            print(f"  Exploitability: {metrics['avg_exploitability']:.2f}")
            print(f"  Speed: {1/metrics['avg_time_per_iteration']:.1f} it/s")
        
        return results
    
    @staticmethod
    def run_all_tests() -> Dict:
        """Run complete test suite."""
        all_results = {}
        
        # Test 1: Game creation
        all_results['game_creation'] = CFRTestSuite.test_game_creation(
            [10, 25, 50, 75, 100]
        )
        
        # Test 2: Network scaling
        all_results['network_scaling'] = CFRTestSuite.test_network_scaling()
        
        # Test 3: Convergence
        all_results['convergence'] = CFRTestSuite.test_convergence(
            game_size=50, num_iterations=100
        )
        
        # Test 4: Memory
        all_results['memory'] = CFRTestSuite.test_memory_efficiency()
        
        # Test 5: Comparison
        all_results['comparison'] = CFRTestSuite.compare_implementations()
        
        return all_results
    
    @staticmethod
    def print_summary(results: Dict) -> None:
        """Print test summary."""
        print("\n" + "="*80)
        print("TEST SUITE SUMMARY")
        print("="*80)
        
        print("\n✅ Game Creation:")
        for size, metrics in results['game_creation'].items():
            print(f"  {size}×{size}: {metrics['num_states']:,} states, "
                  f"{metrics['num_infosets']:,} infosets")
        
        print("\n✅ Network Scaling:")
        for size, metrics in results['network_scaling'].items():
            print(f"  {size}×{size}: {metrics['iter_time']:.2f}s/iter, "
                  f"{metrics['network_params']:,} params")
        
        print("\n✅ Convergence:")
        conv = results['convergence']
        print(f"  Loss: {conv['final_loss']:.4f}")
        print(f"  Exploitability: {conv['exploitability']:.2f} mbb/g")
        
        print("\n✅ Memory:")
        for size, metrics in results['memory'].items():
            print(f"  {size}×{size}: {metrics['estimated_mb']:.1f} MB")


def main():
    """Run test suite."""
    print("\n" + "🧪 "*40)
    print("DEEP CFR TEST SUITE: GAME GRID FRAMEWORK")
    print("🧪 "*40)
    
    # Run all tests
    results = CFRTestSuite.run_all_tests()
    
    # Print summary
    CFRTestSuite.print_summary(results)
    
    print("\n" + "="*80)
    print("✅ ALL TESTS COMPLETE")
    print("="*80)


if __name__ == "__main__":
    main()
