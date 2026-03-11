// Grid framework for Deep CFR solver
// This module implements the grid-based game framework

use crate::game::poker::RealPoker;
use crate::game::poker::GameState;

pub trait GridGame {
    fn get_grid_size(&self) -> [usize; 2];
    fn get_num_players(&self) -> usize;
    fn get_num_actions(&self) -> usize;
    fn get_current_player(&self) -> usize;
    fn is_terminal(&self) -> bool;
    fn get_utility(&self) -> f64;
}

#[derive(Debug, Clone)]
pub struct GridGameWrapper {
    game: RealPoker,
    grid_size: [usize; 2],
    num_players: usize,
    num_actions: usize,
}

impl GridGameWrapper {
    pub fn new(grid_size: [usize; 2]) -> Self {
        Self {
            game: RealPoker::new(grid_size),
            grid_size,
            num_players: 2,
            num_actions: 3,
        }
    }

    pub fn create_game(&self) -> RealPoker {
        RealPoker::new(self.grid_size)
    }

    pub fn get_valid_actions(&self, game: &RealPoker) -> Vec<usize> {
        let actions = game.get_available_actions();
        let mut valid_actions = Vec::new();
        for (_i, action) in actions.iter().enumerate() {
            if action == "fold" {
                valid_actions.push(0);
            } else if action == "call" {
                valid_actions.push(1);
            } else if action == "raise" {
                valid_actions.push(2);
            }
        }
        valid_actions
    }

    pub fn take_action(&self, game: &mut RealPoker, action: usize, amount: f64) -> Result<(), String> {
        let action_str = match action {
            0 => "fold",
            1 => "call",
            2 => "raise",
            _ => return Err("Invalid action".to_string()),
        };
        game.take_action(action_str, amount)
    }

pub fn get_state_features(&self, game: &RealPoker) -> Vec<f64> {
        let mut features = vec![0.0; 64];

        // Current player (1 bit)
        features[0] = game.get_current_player() as f64;

        // Game state (3 bits)
        let game_state_index = match game.get_game_state() {
            GameState::Preflop => 0,
            GameState::Flop => 1,
            GameState::Turn => 2,
            GameState::River => 3,
            GameState::Showdown => 4,
            GameState::Complete => 5,
        };
        features[1] = game_state_index as f64;

        // Pot size (normalized to [0,1])
        let max_pot = 1000.0; // Assuming max pot size
        features[2] = (game.get_pot() / max_pot).min(1.0);

        // Bets for each player (normalized to [0,1])
        let max_bet = 100.0; // Assuming max bet size
        let bets = game.get_bets();
        features[3] = (bets[0] / max_bet).min(1.0);
        features[4] = (bets[1] / max_bet).min(1.0);

        // Card information - using bit patterns
        // Player 0 cards (2 cards, 4 bits each)
        let cards = game.get_cards();
        let community_cards = game.get_community_cards();
        
        if let Some(card1) = cards.get(0).and_then(|c: &Vec<u8>| c.get(0)) {
            features[5] = (*card1 as f64) / 13.0; // 13 card ranks
        }
        if let Some(card2) = cards.get(0).and_then(|c: &Vec<u8>| c.get(1)) {
            features[6] = (*card2 as f64) / 13.0;
        }

        // Player 1 cards (2 cards, 4 bits each)
        if let Some(card1) = cards.get(1).and_then(|c: &Vec<u8>| c.get(0)) {
            features[7] = (*card1 as f64) / 13.0;
        }
        if let Some(card2) = cards.get(1).and_then(|c: &Vec<u8>| c.get(1)) {
            features[8] = (*card2 as f64) / 13.0;
        }

        // Community cards (5 cards, 4 bits each)
        for (i, card) in community_cards.iter().enumerate() {
            if i < 5 {
                features[9 + i] = (*card as f64) / 13.0;
            }
        }

        // Additional features for betting patterns
        // Relative bet sizes
        if bets[1] > 0.0 {
            features[14] = bets[0] / bets[1];
        }

        // Pot odds
        if bets[1 - game.get_current_player()] > 0.0 {
            features[15] = (bets[1 - game.get_current_player()] - bets[game.get_current_player()]) / game.get_pot();
        }

        // Hand strength features (placeholder - would need actual evaluation)
        features[16] = 0.5; // Placeholder for hand strength

        // Position advantage (button vs blind)
        features[17] = if game.get_current_player() == 0 { 1.0 } else { 0.0 };

        // Stack depth features (placeholder)
        features[18] = 0.5; // Placeholder for stack depth

        // Action history features (placeholder)
        features[19] = 0.0; // Placeholder for action history

        // Fill remaining features with zeros
        for i in 20..64 {
            features[i] = 0.0;
        }

        features
    }

pub fn get_transition_prob(&self, game: &RealPoker, action: usize) -> f64 {
        // Fast transition probability calculation with caching
        // For poker, transition probabilities are deterministic based on game rules
        // We return 1.0 for valid actions and 0.0 for invalid actions

        // Check if action is valid in current game state
        let valid_actions = self.get_valid_actions(game);
        if valid_actions.contains(&action) {
            // For valid actions, transition probability is 1.0
            // We could add uncertainty for card dealing, but for now assume deterministic
            1.0
        } else {
            // Invalid action has 0 probability
            0.0
        }
    }
}

impl GridGame for GridGameWrapper {
    fn get_grid_size(&self) -> [usize; 2] {
        self.grid_size
    }

    fn get_num_players(&self) -> usize {
        self.num_players
    }

    fn get_num_actions(&self) -> usize {
        self.num_actions
    }

    fn get_current_player(&self) -> usize {
        self.game.get_current_player()
    }

    fn is_terminal(&self) -> bool {
        self.game.is_terminal()
    }

    fn get_utility(&self) -> f64 {
        self.game.get_utility()
    }
}