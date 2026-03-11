"""
Game Grid Framework: Generic poker game builder for any grid size.
Supports flexible game configurations for comprehensive CFR testing.
"""

from dataclasses import dataclass
from typing import Dict, List, Tuple, Optional, Set
from enum import Enum
import numpy as np
from abc import ABC, abstractmethod


class Action(Enum):
    """Standard poker actions."""
    FOLD = 0
    CALL = 1
    RAISE = 2


@dataclass
class GameConfig:
    """Configuration for grid-based poker games."""
    grid_size: int  # N×N grid (e.g., 50 = 50×50)
    num_players: int = 2
    initial_stack: float = 100.0
    small_blind: float = 0.5
    big_blind: float = 1.0
    board_cards: int = 0  # 0=preflop, 5=river
    actions_per_state: int = 3  # fold, call, raise
    
    @property
    def total_infosets(self) -> int:
        """Estimate total infosets in game."""
        # Conservative estimate: grid_size^2 * board_cards * betting_rounds
        return self.grid_size ** 2 * (self.board_cards + 1) * 10
    
    @property
    def max_states(self) -> int:
        """Maximum number of game states."""
        return self.grid_size ** 2


class GameState:
    """Represents a single game state."""
    
    def __init__(self, config: GameConfig):
        self.config = config
        self.position = (0, 0)  # Current grid position
        self.stacks = [config.initial_stack] * config.num_players
        self.pot = config.small_blind + config.big_blind
        self.history: List[Action] = []
        self.is_terminal = False
        self.winner: Optional[int] = None
        self.payoffs = [0.0] * config.num_players
    
    def is_valid_action(self, action: Action) -> bool:
        """Check if action is legal in current state."""
        if action == Action.FOLD:
            return True
        if action == Action.CALL:
            return self.stacks[self.current_player()] > 0
        if action == Action.RAISE:
            return self.stacks[self.current_player()] >= self.config.big_blind
        return False
    
    def current_player(self) -> int:
        """Get current player to act."""
        return len(self.history) % self.config.num_players
    
    def apply_action(self, action: Action) -> None:
        """Apply action to game state."""
        if not self.is_valid_action(action):
            raise ValueError(f"Invalid action: {action}")
        
        self.history.append(action)
        
        # Update position (simplified grid movement)
        if action == Action.RAISE:
            self.position = (
                (self.position[0] + 1) % self.config.grid_size,
                (self.position[1] + 1) % self.config.grid_size
            )
    
    def __hash__(self):
        return hash((self.position, tuple(self.history)))
    
    def __repr__(self):
        return f"GameState(pos={self.position}, pot={self.pot}, history={self.history})"


class GameTree:
    """Complete game tree for any grid-sized poker game."""

    def __init__(self, config: GameConfig):
        self.config = config
        self.states: Dict[Tuple, GameState] = {}
        self.root = GameState(config)
        self.infoset_map: Dict[str, List[GameState]] = {}
        self._build_tree(max_depth=10)  # Increase depth for better exploration

        # Initialize with root state
        self.states[hash(self.root)] = self.root
        self.infoset_map[self._get_infoset_key(self.root)] = [self.root]

        # Set game properties based on grid size
        self.config.grid_size = config.grid_size
    def _build_tree(self, max_depth: int) -> None:
        """Construct game tree up to max_depth."""
        stack = [(self.root, 0)]
        visited = set()

        while stack:
            state, depth = stack.pop()

            if depth >= max_depth or state.is_terminal:
                continue

            state_hash = hash(state)
            if state_hash in visited:
                continue
            visited.add(state_hash)

            # Generate legal actions
            for action in Action:
                if state.is_valid_action(action):
                    next_state = self._get_next_state(state, action)
                    stack.append((next_state, depth + 1))
                    self.states[hash(next_state)] = next_state

                    # Map to infoset
                    infoset_key = self._get_infoset_key(next_state)
                    if infoset_key not in self.infoset_map:
                        self.infoset_map[infoset_key] = []
                    self.infoset_map[infoset_key].append(next_state)

    def _get_next_state(self, state: GameState, action: Action) -> GameState:
        """Generate next game state from action."""
        new_state = GameState(self.config)
        new_state.position = state.position
        new_state.stacks = state.stacks.copy()
        new_state.pot = state.pot
        new_state.history = state.history + [action]

        # Apply action effects
        if action == Action.FOLD:
            new_state.is_terminal = True
            new_state.winner = 1 - state.current_player()
            new_state.payoffs[new_state.winner] = state.pot
        elif action == Action.CALL:
            new_state.pot += new_state.stacks[state.current_player()] * 0.1
        elif action == Action.RAISE:
            raise_amount = new_state.stacks[state.current_player()] * 0.2
            new_state.stacks[state.current_player()] -= raise_amount
            new_state.pot += raise_amount

        return new_state

    def _get_infoset_key(self, state: GameState) -> str:
        """Get infoset key for information abstraction."""
        return f"pos_{state.position}_history_{len(state.history)}"

    def get_infosets(self) -> Dict[str, List[GameState]]:
        """Get all infosets in the game."""
        return self.infoset_map

    def get_num_infosets(self) -> int:
        """Total number of information sets."""
        return len(self.infoset_map)

    def get_num_states(self) -> int:
        """Total number of game states."""
        return len(self.states)


class GameFactory:
    """Factory for creating games of various sizes and configurations."""

    @staticmethod
    def create_poker_game(grid_size: int, **kwargs) -> GameTree:
        """Create a poker game with specified grid size."""
        config = GameConfig(grid_size=grid_size, **kwargs)
        return GameTree(config)

    @staticmethod
    def create_test_suite(grid_sizes: List[int]) -> Dict[int, GameTree]:
        """Create a suite of games for comprehensive testing."""
        return {size: GameFactory.create_poker_game(size) for size in grid_sizes}

    @staticmethod
    def get_benchmark_suite() -> Dict[str, GameTree]:
        """Predefined suite for benchmarking CFR solvers."""
        return {
            'small': GameFactory.create_poker_game(10),
            'medium': GameFactory.create_poker_game(25),
            'baseline': GameFactory.create_poker_game(50),
            'large': GameFactory.create_poker_game(75),
            'xlarge': GameFactory.create_poker_game(100),
        }


class GameAnalyzer:
    """Analyze game properties for CFR solver testing."""

    @staticmethod
    def analyze_game(game: GameTree) -> Dict:
        """Get detailed game metrics."""
        return {
            'num_states': game.get_num_states(),
            'num_infosets': game.get_num_infosets(),
            'grid_size': game.config.grid_size,
            'config': game.config,
        }

    @staticmethod
    def compare_games(games: Dict[str, GameTree]) -> Dict:
        """Compare multiple games by size."""
        return {
            name: GameAnalyzer.analyze_game(game)
            for name, game in games.items()
        }