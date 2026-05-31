//! Query and search functionality for embeddings

use crate::embeddings::storage;
use sqlx::SqlitePool;
use tracing::info;

/// Generate query embedding from natural language
pub fn generate_query_embedding(query: &str, dimension: usize) -> Vec<f32> {
    // Simple approach: hash-based embedding (replace with BERT/sentence-transformers later)
    let mut embedding = vec![0.0f32; dimension];

    // Extract key features from query
    let lower_query = query.to_lowercase();
    let words: Vec<&str> = lower_query
        .split_whitespace()
        .filter(|w| w.len() > 3)
        .collect();

    // Hash each word into embedding space
    for word in words {
        let hash = simple_hash(word);
        for (i, &h) in hash.iter().enumerate().take(dimension / 8) {
            embedding[i] += (h as f32 - 0.5) * 0.1;
        }
    }

    // Normalize
    let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        embedding = embedding.into_iter().map(|x| x / norm).collect();
    }

    embedding
}

/// Find most similar entities to a query using cosine similarity
pub async fn semantic_search(
    pool: &SqlitePool,
    query_embedding: &[f32],
    top_k: usize,
) -> Result<Vec<(String, String, f32)>, sqlx::Error> {
    info!("Performing semantic search for {} entities", top_k);

    // Get all entity embeddings from database
    let entities = storage::get_all_entity_embeddings(pool).await?;

    // Calculate cosine similarity for each entity
    let mut similarities: Vec<(String, String, f32)> = Vec::new();

    for entity in entities {
        let (entity_id, embedding_type, embedding) = entity;
        let similarity = cosine_similarity(query_embedding, &embedding);

        if similarity > 0.0 {
            similarities.push((entity_id, embedding_type, similarity));
        }
    }

    // Sort by similarity and return top-k
    similarities.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());

    Ok(similarities.into_iter().take(top_k).collect())
}

/// Cosine similarity between two vectors
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot_product: f32 = a.iter()
        .zip(b.iter())
        .map(|(x, y)| x * y)
        .sum();

    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot_product / (norm_a * norm_b)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity_identical() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![1.0, 2.0, 3.0];
        
        let sim = cosine_similarity(&a, &b);
        assert!((sim - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0];
        
        let sim = cosine_similarity(&a, &b);
        assert!((sim - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_cosine_similarity_opposite() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![-1.0, -2.0, -3.0];
        
        let sim = cosine_similarity(&a, &b);
        assert!((sim + 1.0).abs() < 0.001);
    }

    #[test]
    fn test_query_embedding_generation() {
        let embedding = generate_query_embedding("user authentication", 64);
        
        assert_eq!(embedding.len(), 64);
        
        // Check normalization
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 0.001);
    }
}
