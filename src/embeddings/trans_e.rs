//! TransE Knowledge Graph Embedding Model
//!
//! Implements the TransE scoring function for link prediction.
//! Models relations as translations: h + r ≈ t

use rand::prelude::*;
use std::collections::HashMap;

/// TransE Scoring Function
/// 
/// The core idea: relations are translations in vector space
/// f_r(h,t) = -||h + r - t|| (negative distance)
#[derive(Debug, Clone)]
pub struct TransEModel {
    /// Entity embeddings: entity_id -> embedding vector
    pub entity_embeddings: HashMap<String, Vec<f32>>,
    
    /// Relation embeddings: relation_type -> embedding vector
    pub relation_embeddings: HashMap<String, Vec<f32>>,
    
    /// Embedding dimension
    dimension: usize,
}

impl TransEModel {
    /// Create a new TransE model with specified dimension
    pub fn new(dimension: usize) -> Self {
        Self {
            entity_embeddings: HashMap::new(),
            relation_embeddings: HashMap::new(),
            dimension,
        }
    }

    /// Add or update an entity embedding
    pub fn add_entity(&mut self, id: String, embedding: Vec<f32>) {
        if embedding.len() != self.dimension {
            panic!(
                "Embedding dimension mismatch: expected {}, got {}",
                self.dimension,
                embedding.len()
            );
        }
        self.entity_embeddings.insert(id, embedding);
    }

    /// Add or update a relation embedding
    pub fn add_relation(&mut self, relation_type: String, embedding: Vec<f32>) {
        if embedding.len() != self.dimension {
            panic!(
                "Embedding dimension mismatch: expected {}, got {}",
                self.dimension,
                embedding.len()
            );
        }
        self.relation_embeddings.insert(relation_type, embedding);
    }

    /// Score a triple (head, relation, tail)
    /// 
    /// Higher score = more likely to be valid
    /// Score is negative Lp distance: -||h + r - t||
    pub fn score(&self, head_id: &str, relation: &str, tail_id: &str) -> f32 {
        let h = match self.entity_embeddings.get(head_id) {
            Some(v) => v,
            None => return f32::NEG_INFINITY,
        };

        let t = match self.entity_embeddings.get(tail_id) {
            Some(v) => v,
            None => return f32::NEG_INFINITY,
        };

        let r = match self.relation_embeddings.get(relation) {
            Some(v) => v,
            None => return f32::NEG_INFINITY,
        };

        // Compute h + r - t
        let distance = self.l2_distance(&self.add_vector(h, r), t);

        // Return negative distance (higher is better)
        -distance
    }

    /// Compute L2 distance between two vectors
    fn l2_distance(&self, a: &[f32], b: &[f32]) -> f32 {
        let sum: f32 = a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y) * (x - y))
            .sum();

        sum.sqrt()
    }

    /// Compute L1 distance between two vectors
    fn l1_distance(&self, a: &[f32], b: &[f32]) -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .sum()
    }

    /// Add two vectors element-wise
    fn add_vector(&self, a: &[f32], b: &[f32]) -> Vec<f32> {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| x + y)
            .collect()
    }

    /// Predict likely tail entities for (head, relation)
    pub fn predict_tail(&self, head_id: &str, relation: &str, top_k: usize) -> Vec<(String, f32)> {
        let mut predictions: Vec<(String, f32)> = self.entity_embeddings.keys()
            .filter(|&id| id != head_id)
            .map(|tail_id| {
                let score = self.score(head_id, relation, tail_id);
                (tail_id.clone(), score)
            })
            .collect();

        // Sort by score (descending)
        predictions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        predictions.into_iter().take(top_k).collect()
    }

    /// Predict likely relations for (head, tail)
    pub fn predict_relation(&self, head_id: &str, tail_id: &str, top_k: usize) -> Vec<(String, f32)> {
        let mut predictions: Vec<(String, f32)> = self.relation_embeddings.keys()
            .map(|relation| {
                let score = self.score(head_id, relation, tail_id);
                (relation.clone(), score)
            })
            .collect();

        predictions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        predictions.into_iter().take(top_k).collect()
    }

    /// Get entity embedding
    pub fn get_entity_embedding(&self, id: &str) -> Option<&Vec<f32>> {
        self.entity_embeddings.get(id)
    }

    /// Get relation embedding
    pub fn get_relation_embedding(&self, relation: &str) -> Option<&Vec<f32>> {
        self.relation_embeddings.get(relation)
    }

    /// Get mutable reference to entity embedding
    pub fn get_entity_embedding_mut(&mut self, id: &str) -> Option<&mut Vec<f32>> {
        self.entity_embeddings.get_mut(id)
    }

    /// Get mutable reference to relation embedding
    pub fn get_relation_embedding_mut(&mut self, relation: &str) -> Option<&mut Vec<f32>> {
        self.relation_embeddings.get_mut(relation)
    }

    /// Get all entity IDs
    pub fn entity_ids(&self) -> Vec<String> {
        self.entity_embeddings.keys().cloned().collect()
    }

    /// Get all relation types
    pub fn relation_types(&self) -> Vec<&String> {
        self.relation_embeddings.keys().collect()
    }

    /// Get dimension
    pub fn dimension(&self) -> usize {
        self.dimension
    }
}

/// Initialize embedding with Xavier/Glorot initialization
pub fn initialize_embedding(dimension: usize, seed: Option<u64>) -> Vec<f32> {
    let mut rng = seed.map(|s| StdRng::seed_from_u64(s)).unwrap_or_else(|| StdRng::from_entropy());

    // Xavier initialization
    let limit = (6.0 / (dimension as f32)).sqrt();

    (0..dimension)
        .map(|_| rng.gen_range(-limit..limit))
        .collect()
}

/// Initialize embedding from code content using simple heuristics
pub fn initialize_from_code(
    entity_id: &str,
    signature: Option<&str>,
    file_path: &str,
    dimension: usize,
) -> Vec<f32> {
    let mut embedding = vec![0.0f32; dimension];

    // Feature 1: Name-based hashing
    if let Some(sig) = signature {
        let hash = simple_hash(sig);
        for (i, &h) in hash.iter().enumerate().take(dimension) {
            embedding[i] = (h as f32 - 0.5) * 2.0;
        }
    }

    // Feature 2: File path characteristics
    let path_features = extract_path_features(file_path);
    for (i, &feat) in path_features.iter().enumerate().take(dimension / 4) {
        embedding[i] = feat * 0.5;
    }

    // Feature 3: Function length indicators
    let length_features = extract_length_features(entity_id);
    for (i, &feat) in length_features.iter().enumerate().take(dimension / 4) {
        embedding[dimension / 4 + i] = feat * 0.5;
    }

    // Normalize
    let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        embedding = embedding.into_iter().map(|x| x / norm).collect();
    }

    embedding
}

/// Simple hash function for string to u64 vector
fn simple_hash(s: &str) -> Vec<u64> {
    let mut hashes = vec![0u64; 8];
    for (i, c) in s.chars().enumerate() {
        let h = (c as u64) ^ ((i as u64).rotate_left(3));
        hashes[i % 8] ^= h;
    }
    hashes
}

/// Extract features from file path
fn extract_path_features(path: &str) -> Vec<f32> {
    vec![
        path.len() as f32 / 100.0,
        path.matches('/').count() as f32 / 10.0,
        if path.contains("test") { 1.0 } else { 0.0 },
        if path.contains("src") { 1.0 } else { 0.0 },
    ]
}

/// Extract features from entity ID length
fn extract_length_features(entity_id: &str) -> Vec<f32> {
    vec![
        entity_id.len() as f32 / 50.0,
        if entity_id.contains(':') { 1.0 } else { 0.0 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trans_e_initialization() {
        let model = TransEModel::new(128);
        assert_eq!(model.dimension(), 128);
        assert!(model.entity_ids().is_empty());
    }

    #[test]
    fn test_embedding_initialization() {
        let embedding = initialize_embedding(64, Some(42));
        assert_eq!(embedding.len(), 64);
        
        // Check that values are in reasonable range
        for &v in &embedding {
            assert!(v >= -1.0 && v <= 1.0);
        }
    }

    #[test]
    fn test_score_computation() {
        let mut model = TransEModel::new(64);

        // Add simple entities and relation
        model.add_entity("func1".to_string(), vec![1.0; 64]);
        model.add_entity("func2".to_string(), vec![2.0; 64]);
        model.add_relation("Calls".to_string(), vec![1.0; 64]);

        // Score should be higher for valid triple (func1, Calls, func2)
        let valid_score = model.score("func1", "Calls", "func2");
        let invalid_score = model.score("func1", "Calls", "func1");

        assert!(valid_score > invalid_score);
    }

    #[test]
    fn test_predict_tail() {
        let mut model = TransEModel::new(64);

        // Add entities
        for i in 0..5 {
            let id = format!("func{}", i);
            model.add_entity(id, vec![i as f32; 64]);
        }

        // Add relation
        model.add_relation("Calls".to_string(), vec![1.0; 64]);

        // Predict tails for func0
        let predictions = model.predict_tail("func0", "Calls", 3);
        
        assert_eq!(predictions.len(), 3);
        assert!(predictions[0].0 != "func0"); // Should not include itself
    }
}
