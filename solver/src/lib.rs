// Core library for Deep CFR solver
// This module exports the main solver functionality

pub mod game;
pub mod cfr;
pub mod utils;

pub use game::poker::RealPoker;
pub use game::GridGame;
pub use game::GridGameWrapper;
pub use cfr::trainer::Trainer;
pub use cfr::network::Network;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_creation() {
        let network = Network::default();
        assert!(network.num_parameters() > 0);
    }

    #[test]
    fn test_trainer_creation() {
        let trainer = Trainer::default();
        assert_eq!(trainer.grid_size, [50, 50]);
        assert_eq!(trainer.num_players, 2);
    }
}