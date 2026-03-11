// Neural network implementation for Deep CFR solver
// This module implements a neural network from scratch without external ML libraries

use ndarray::{Array1, Array2};
use rand::Rng;

#[derive(Debug, Clone)]
pub struct Network {
    layers: Vec<Layer>,
}

#[derive(Debug, Clone)]
struct Layer {
    weights: Array2<f64>,
    biases: Array1<f64>,
    activation: Activation,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Activation {
    ReLU,
    Tanh,
    Sigmoid,
    Linear,
}

impl Network {
    pub fn new(input_size: usize, output_size: usize, hidden_layers: &[usize]) -> Self {
        let mut layers = Vec::new();

        let mut current_size = input_size;
        let mut rng = rand::thread_rng();

        // Create hidden layers
        for &hidden_size in hidden_layers {
            // Weights shape: (output_size, input_size) for matrix-vector multiplication
            let mut weights_data = vec![0.0; hidden_size * current_size];
            for w in weights_data.iter_mut() {
                *w = rng.gen_range(-0.1..0.1);
            }
            let weights = Array2::from_shape_vec((hidden_size, current_size), weights_data).unwrap();
            let biases = Array1::zeros(hidden_size);
            layers.push(Layer {
                weights,
                biases,
                activation: Activation::ReLU,
            });
            current_size = hidden_size;
        }

        // Create output layer
        let mut weights_data = vec![0.0; output_size * current_size];
        for w in weights_data.iter_mut() {
            *w = rng.gen_range(-0.1..0.1);
        }
        let weights = Array2::from_shape_vec((output_size, current_size), weights_data).unwrap();
        let biases = Array1::zeros(output_size);
        layers.push(Layer {
            weights,
            biases,
            activation: Activation::Linear,
        });

        Self {
            layers,
        }
    }

    pub fn forward(&self, input: &[f64]) -> Vec<f64> {
        let mut output = Array1::from_vec(input.to_vec());
        for layer in &self.layers {
            // Matrix-vector multiplication: weights (rows x cols) dot output (cols,) -> (rows,)
            let weighted: Array1<f64> = layer.weights.dot(&output) + &layer.biases;
            output = self.apply_activation(weighted, &layer.activation);
        }
        output.to_vec()
    }

    /// Forward pass that also stores intermediate values for backprop
    fn forward_with_cache(&self, input: &[f64]) -> (Vec<f64>, Vec<Array1<f64>>, Vec<Array1<f64>>) {
        let mut output = Array1::from_vec(input.to_vec());
        let mut pre_activations: Vec<Array1<f64>> = Vec::new();
        let mut post_activations: Vec<Array1<f64>> = Vec::new();
        
        post_activations.push(output.clone());

        for layer in &self.layers {
            let pre_act: Array1<f64> = layer.weights.dot(&output) + &layer.biases;
            pre_activations.push(pre_act.clone());
            output = self.apply_activation(pre_act, &layer.activation);
            post_activations.push(output.clone());
        }
        
        (output.to_vec(), pre_activations, post_activations)
    }

    pub fn forward_batch(&self, inputs: &[Vec<f64>]) -> Vec<Vec<f64>> {
        inputs.iter().map(|input| self.forward(input)).collect()
    }

    pub fn train_step(&mut self, inputs: &[Vec<f64>], targets: &[Vec<f64>], learning_rate: f64) -> f64 {
        if inputs.is_empty() || inputs.len() != targets.len() {
            return 0.0;
        }

        let mut total_loss = 0.0;
        
        for (input, target) in inputs.iter().zip(targets.iter()) {
            let (output, pre_activations, post_activations) = self.forward_with_cache(input);
            
            // Calculate loss (MSE)
            let output_arr = Array1::from_vec(output);
            let target_arr = Array1::from_vec(target.clone());
            let diff = &output_arr - &target_arr;
            let loss = diff.mapv(|x| x * x).sum() / 2.0;
            total_loss += loss;

            // Backpropagation - simplified version without shape issues
            let mut delta: Array1<f64> = diff;
            
            // Work backwards through layers
            for i in (0..self.layers.len()).rev() {
                let layer = &mut self.layers[i];
                
                // Get previous activations (post_activations[i] is the input to this layer)
                let prev_output = if i == 0 {
                    Array1::from_vec(input.to_vec())
                } else {
                    post_activations[i].clone()
                };
                
                // Gradient for biases: just delta
                let bias_grad = delta.clone();
                
                // Gradient for weights: delta outer prev_output
                // weights shape: (output_size, input_size)
                // delta shape: (output_size,)
                // prev_output shape: (input_size,)
                // weight_grad shape: (output_size, input_size)
                let output_size = layer.weights.nrows();
                let input_size = layer.weights.ncols();
                
                let mut weight_grad_data = vec![0.0; output_size * input_size];
                for r in 0..output_size {
                    for c in 0..input_size {
                        weight_grad_data[r * input_size + c] = delta[r] * prev_output[c];
                    }
                }
                let weight_grad = Array2::from_shape_vec((output_size, input_size), weight_grad_data).unwrap();
                
                // Update weights and biases
                layer.weights = &layer.weights - &(weight_grad * learning_rate);
                layer.biases = &layer.biases - &(bias_grad * learning_rate);
                
                // Calculate delta for previous layer (if not input layer)
                if i > 0 {
                    // Use transposed weights to backpropagate
                    let weights_t = layer.weights.t();
                    let delta_prev: Array1<f64> = weights_t.dot(&delta);
                    
                    // Get activation derivative
                    let pre_act = &pre_activations[i - 1];
                    let deriv = match layer.activation {
                        Activation::ReLU => pre_act.mapv(|x| if x > 0.0 { 1.0 } else { 0.0 }),
                        Activation::Tanh => pre_act.mapv(|x| 1.0 - x.tanh().powi(2)),
                        Activation::Sigmoid => {
                            let sig = pre_act.mapv(|x| 1.0 / (1.0 + (-x).exp()));
                            sig.mapv(|x| x * (1.0 - x))
                        }
                        Activation::Linear => Array1::from_vec(vec![1.0; pre_act.len()]),
                    };
                    
                    delta = delta_prev * deriv;
                }
            }
        }
        
        total_loss / inputs.len() as f64
    }

    pub fn train_epoch(&mut self, inputs: &[Vec<f64>], targets: &[Vec<f64>], epochs: usize, learning_rate: f64) -> f64 {
        let mut total_loss = 0.0;
        for _ in 0..epochs {
            total_loss += self.train_step(inputs, targets, learning_rate);
        }
        total_loss / epochs as f64
    }

    fn apply_activation(&self, input: Array1<f64>, activation: &Activation) -> Array1<f64> {
        match activation {
            Activation::ReLU => input.mapv(|x| if x > 0.0 { x } else { 0.0 }),
            Activation::Tanh => input.mapv(f64::tanh),
            Activation::Sigmoid => input.mapv(|x| 1.0 / (1.0 + (-x).exp())),
            Activation::Linear => input,
        }
    }

    pub fn num_parameters(&self) -> usize {
        self.layers.iter().map(|layer| {
            layer.weights.len() + layer.biases.len()
        }).sum()
    }
}

impl Default for Network {
    fn default() -> Self {
        Self::new(64, 3, &[128, 64]) // Default: 64 input, 3 output, [128, 64] hidden
    }
}
