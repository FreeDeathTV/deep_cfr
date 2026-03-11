// Trainer implementation for Deep CFR solver
// This module implements the training loop and backpropagation

use crate::cfr::network::Network;
use crate::game::grid::GridGameWrapper;
use crate::game::poker::RealPoker;
use crate::game::grid::GridGame;
use rand::Rng;

#[derive(Debug, Clone)]
pub struct Trainer {
    pub network: Network,
    pub game: GridGameWrapper,
    learning_rate: f64,
    batch_size: usize,
    epochs: usize,
}

impl Trainer {
    pub fn new(network: Network, game: GridGameWrapper, learning_rate: f64, batch_size: usize, epochs: usize) -> Self {
        Self {
            network,
            game,
            learning_rate,
            batch_size,
            epochs,
        }
    }

    pub fn train(&mut self) -> f64 {
        let mut total_loss = 0.0;
        for epoch in 0..self.epochs {
            let (inputs, targets) = self.generate_training_data(self.batch_size);
            let epoch_loss = self.network.train_step(&inputs, &targets, self.learning_rate);
            total_loss += epoch_loss;
            println!("Epoch {} - Loss: {:.4}", epoch + 1, epoch_loss);
        }
        total_loss / self.epochs as f64
    }

    fn generate_training_data(&self, batch_size: usize) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
        let mut inputs = Vec::with_capacity(batch_size);
        let mut targets = Vec::with_capacity(batch_size);

        for _ in 0..batch_size {
            let game = self.game.create_game();
            let state_features = self.game.get_state_features(&game);
            let valid_actions = self.game.get_valid_actions(&game);

            // Generate target probabilities (uniform for now, would use regret matching in full CFR)
            let mut target_probs = vec![0.0; self.game.get_num_actions()];
            let valid_count = valid_actions.len() as f64;
            for &action in &valid_actions {
                target_probs[action] = 1.0 / valid_count;
            }

            inputs.push(state_features);
            targets.push(target_probs);
        }

        (inputs, targets)
    }

    pub fn evaluate(&self, game_state: &RealPoker) -> Vec<f64> {
        let state_features = self.game.get_state_features(game_state);
        self.network.forward(&state_features)
    }

    pub fn play_game(&mut self) -> Vec<f64> {
        let mut game = self.game.create_game();
        let mut utilities = Vec::new();

        while !game.is_terminal() {
            let action_probs = self.evaluate(&game);
            let action = self.select_action(&action_probs);
            self.game.take_action(&mut game, action, 0.0).unwrap();
        }

        utilities.push(game.get_utility());
        utilities
    }

    fn select_action(&self, probs: &[f64]) -> usize {
        // Simple epsilon-greedy for now
        let epsilon = 0.1;
        let mut rng = rand::thread_rng();
        if rng.gen::<f64>() < epsilon {
            // Random action
            rng.gen::<usize>() % probs.len()
        } else {
            // Greedy action
            probs.iter().enumerate().max_by(|&(_i, v), &(_j, w)| v.partial_cmp(w).unwrap()).unwrap().0
        }
    }
}

impl Default for Trainer {
    fn default() -> Self {
        let network = Network::default();
        let game = GridGameWrapper::new([3, 3]);
        Self::new(network, game, 0.01, 32, 10)
    }
}

