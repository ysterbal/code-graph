//! Knowledge Graph Embeddings for Code Graph Tool
//!
//! Provides semantic understanding of code through entity and relation embeddings.
//! Uses TransE-based models for efficient link prediction and semantic search.

pub mod storage;
pub mod trans_e;
pub mod trainer;
pub mod query;

// Re-export specific items to avoid conflicts
pub use storage::{
    init_embeddings_schema,
    store_entity_embedding,
    get_entity_embedding,
    store_relation_embedding,
    get_relation_embedding,
    get_all_entity_embeddings,
    delete_entity_embedding,
    clear_all_embeddings,
    save_training_session,
    TrainingMetrics,
};
pub use trans_e::{TransEModel, initialize_embedding, initialize_from_code};
pub use trainer::train_transe;
pub use query::{generate_query_embedding, semantic_search, cosine_similarity};

/// Default embedding dimensions based on entity type
#[derive(Debug, Clone, Copy)]
pub enum EmbeddingDimension {
    Function = 128,
    Class = 96,
    File = 64,
    Module = 80,
}

impl EmbeddingDimension {
    pub fn for_entity_type(entity_type: &str) -> usize {
        match entity_type {
            "Function" => Self::Function as usize,
            "Class" => Self::Class as usize,
            "File" => Self::File as usize,
            "Module" => Self::Module as usize,
            _ => Self::Function as usize, // Default to function dimension
        }
    }
}

/// Default training hyperparameters
#[derive(Debug, Clone)]
pub struct TrainingConfig {
    pub dimension: usize,
    pub learning_rate: f32,
    pub margin: f32,
    pub epochs: usize,
    pub negative_count: usize,
    pub batch_size: usize,
    pub warmup_epochs: usize,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            dimension: 128,
            learning_rate: 0.005,
            margin: 4.0,
            epochs: 300,
            negative_count: 10,
            batch_size: 256,
            warmup_epochs: 10,
        }
    }
}

impl TrainingConfig {
    /// Optimized config for small codebases (<10K entities)
    pub fn small_optimized() -> Self {
        Self {
            dimension: 64,
            learning_rate: 0.01,
            margin: 2.0,
            epochs: 500,
            negative_count: 5,
            batch_size: 128,
            warmup_epochs: 20,
        }
    }

    /// Optimized config for medium codebases (10K-100K entities)
    pub fn medium_optimized() -> Self {
        Self {
            dimension: 128,
            learning_rate: 0.005,
            margin: 4.0,
            epochs: 300,
            negative_count: 10,
            batch_size: 256,
            warmup_epochs: 10,
        }
    }

    /// Optimized config for large codebases (>100K entities)
    pub fn large_optimized() -> Self {
        Self {
            dimension: 256,
            learning_rate: 0.003,
            margin: 6.0,
            epochs: 200,
            negative_count: 20,
            batch_size: 512,
            warmup_epochs: 15,
        }
    }
}

impl TrainingConfig {
    /// Create config for small codebase (<10K entities)
    pub fn small() -> Self {
        Self {
            dimension: 64,
            ..Default::default()
        }
    }

    /// Create config for medium codebase (10K-100K entities)
    pub fn medium() -> Self {
        Self {
            dimension: 128,
            ..Default::default()
        }
    }

    /// Create config for large codebase (>100K entities)
    pub fn large() -> Self {
        Self {
            dimension: 256,
            ..Default::default()
        }
    }
}
