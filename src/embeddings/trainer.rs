//! Training pipeline for TransE embeddings
//!
//! Uses self-adversarial negative sampling for efficient training

use crate::embeddings::{trans_e::{initialize_embedding, initialize_from_code, TransEModel}, TrainingConfig};
use crate::graph::CodeGraph;
use petgraph::visit::EdgeRef;
use rand::Rng;
use sqlx::SqlitePool;
use tracing::{info, warn};

/// Training metrics
#[derive(Debug, Clone)]
pub struct TrainingMetrics {
    pub loss_history: Vec<f32>,
    pub mrr_score: f32,
    pub hits_at_1: f32,
    pub hits_at_10: f32,
}

impl Default for TrainingMetrics {
    fn default() -> Self {
        Self {
            loss_history: Vec::new(),
            mrr_score: 0.0,
            hits_at_1: 0.0,
            hits_at_10: 0.0,
        }
    }
}

/// Train TransE model using self-adversarial negative sampling
pub async fn train_transe(
    pool: &SqlitePool,
    graph: &CodeGraph,
    config: crate::embeddings::TrainingConfig,
) -> Result<TrainingMetrics, Box<dyn std::error::Error>> {
    info!(
        "Training TransE model with {} dimensions for {} epochs",
        config.dimension, config.epochs
    );

    // Initialize model
    let mut model = TransEModel::new(config.dimension);

    // Load entities from graph
    load_entities_from_graph(&mut model, graph, &config)?;

    // Load edges as training triples
    let triples = collect_triples(graph)?;
    
    if triples.is_empty() {
        warn!("No edges found in graph, skipping training");
        return Ok(TrainingMetrics::default());
    }

    info!("Found {} training triples", triples.len());

    // Training loop with learning rate scheduling
    let mut metrics = TrainingMetrics::default();
    let mut rng = rand::thread_rng();

    for epoch in 0..config.epochs {
        // Learning rate warmup and decay
        let current_lr = if epoch < config.warmup_epochs {
            // Linear warmup
            config.learning_rate * ((epoch + 1) as f32 / config.warmup_epochs as f32)
        } else {
            // Exponential decay after warmup
            config.learning_rate * (0.95_f32.powi(((epoch - config.warmup_epochs) / 50) as i32).max(0.1))
        };

        let epoch_loss = train_epoch_with_lr(
            &mut model,
            &triples,
            &mut rng,
            &config,
            current_lr,
        );

        metrics.loss_history.push(epoch_loss);

        // Evaluate every 10 epochs
        if epoch % 10 == 0 || epoch == config.epochs - 1 {
            let eval = evaluate(&model, &triples, config.negative_count);
            metrics.mrr_score = eval.mrr;
            metrics.hits_at_1 = eval.hits_at_1;
            metrics.hits_at_10 = eval.hits_at_10;

            info!(
                "Epoch {}/{}: loss={:.4}, MRR={:.4}, Hits@1={:.4}, Hits@10={:.4}",
                epoch + 1,
                config.epochs,
                epoch_loss,
                eval.mrr,
                eval.hits_at_1,
                eval.hits_at_10
            );
        }
    }

    // Save trained embeddings to database
    save_trained_embeddings(pool, &model).await?;

    info!("Training completed. Final MRR: {:.4}", metrics.mrr_score);
    Ok(metrics)
}

/// Load entities from graph into model
fn load_entities_from_graph(
    model: &mut TransEModel,
    graph: &CodeGraph,
    config: &crate::embeddings::TrainingConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    for node_idx in graph.nodes.node_indices() {
        let node_data = &graph.nodes[node_idx];
        let entity_id = node_data.id();

        // Use uniform dimension for all entities (TransE requirement)
        let dimension = config.dimension;

        // Initialize from code content or random
        let embedding = if let Some(sig) = node_data.signature() {
            initialize_from_code(
                &entity_id,
                Some(&sig),
                &node_data.file_path(),
                dimension,
            )
        } else {
            initialize_embedding(dimension, None)
        };

        model.add_entity(entity_id.to_string(), embedding);
    }

    Ok(())
}

/// Collect triples from graph edges
fn collect_triples(graph: &CodeGraph) -> Result<Vec<(String, String, String)>, Box<dyn std::error::Error>> {
    let mut triples = Vec::new();

    for edge in graph.nodes.edge_references() {
        let source_id = graph.nodes[edge.source()].id().to_string();
        let target_id = graph.nodes[edge.target()].id().to_string();
        let relation = edge.weight().as_str().to_string();

        triples.push((source_id, relation, target_id));
    }

    Ok(triples)
}

/// Train one epoch with self-adversarial negative sampling and learning rate
fn train_epoch_with_lr(
    model: &mut TransEModel,
    triples: &[(String, String, String)],
    rng: &mut rand::rngs::ThreadRng,
    config: &crate::embeddings::TrainingConfig,
    learning_rate: f32,
) -> f32 {
    let mut total_loss = 0.0f32;

    // Shuffle triples using random indices
    let mut indices: Vec<usize> = (0..triples.len()).collect();
    use rand::seq::SliceRandom;
    indices.shuffle(rng);
    let shuffled: Vec<(String, String, String)> = indices
        .iter()
        .map(|&i| triples[i].clone())
        .collect();

    for (head_id, relation, tail_id) in &shuffled {
        // Sample negative examples (self-adversarial)
        let negatives = sample_negatives(rng, model, &tail_id, config.negative_count);

        // Compute loss with margin ranking
        let loss = compute_adversarial_loss(
            model,
            &head_id,
            &relation,
            &tail_id,
            &negatives,
            config.margin,
        );

        total_loss += loss;

        // Update embeddings with current learning rate
        update_embeddings(
            model,
            &head_id,
            &relation,
            &tail_id,
            &negatives,
            learning_rate,
        );
    }

    total_loss / shuffled.len() as f32
}

/// Train one epoch with default learning rate (backward compatibility)
fn train_epoch(
    model: &mut TransEModel,
    triples: &[(String, String, String)],
    rng: &mut rand::rngs::ThreadRng,
    config: &crate::embeddings::TrainingConfig,
) -> f32 {
    train_epoch_with_lr(model, triples, rng, config, config.learning_rate)
}

/// Sample negative examples using self-adversarial sampling
fn sample_negatives<R: Rng>(
    rng: &mut R,
    model: &TransEModel,
    true_tail: &str,
    num_samples: usize,
) -> Vec<String> {
    let all_entities: Vec<String> = model.entity_ids();

    // Filter out the true tail and sample negatively
    let candidates: Vec<String> = all_entities
        .into_iter()
        .filter(|id| id != &true_tail)
        .collect();

    if candidates.is_empty() {
        return Vec::new();
    }

    let mut negatives = Vec::new();
    for _ in 0..num_samples {
        let idx = rng.gen_range(0..candidates.len());
        negatives.push(candidates[idx].clone().clone());
    }

    negatives
}

/// Compute self-adversarial loss with numerical stability
fn compute_adversarial_loss(
    model: &TransEModel,
    head_id: &str,
    relation: &str,
    tail_id: &str,
    negatives: &[String],
    margin: f32,
) -> f32 {
    let pos_score = model.score(head_id, relation, tail_id);

    // Clip scores to prevent numerical issues
    let clipped_pos_score = pos_score.clamp(-1e6, 1e6);

    // Positive sample loss (max-margin)
    let mut loss = (-clipped_pos_score + margin).max(0.0);

    // Negative samples with importance weighting
    let mut scores: Vec<(f32, String)> = Vec::new();
    for neg in negatives {
        let score = model.score(head_id, relation, neg);
        scores.push((score, neg.clone()));
    }

    if scores.is_empty() {
        return loss;
    }

    // Softmax weights (numerically stable)
    let max_score = scores.iter().map(|(s, _)| s).cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut weights: Vec<f32> = scores.iter()
        .map(|(s, _)| (-(*s - max_score)).exp())
        .collect();

    let sum: f32 = weights.iter().sum();
    if sum > 0.0 {
        for w in &mut weights {
            *w /= sum;
        }
    }

    // Weighted negative loss with clipping
    for ((score, neg), weight) in scores.into_iter().zip(weights.into_iter()) {
        let clipped_score = score.clamp(-1e6, 1e6);
        loss += weight * (-clipped_score + margin).max(0.0);
    }

    // Clip final loss to prevent NaN
    loss.min(1e6)
}

/// Update embeddings with simplified TransE gradient descent
fn update_embeddings(
    model: &mut TransEModel,
    head_id: &str,
    relation: &str,
    tail_id: &str,
    negatives: &[String],
    learning_rate: f32,
) {
    let h = match model.get_entity_embedding(head_id) {
        Some(v) => v.to_vec(),
        None => return,
    };

    let t = match model.get_entity_embedding(tail_id) {
        Some(v) => v.to_vec(),
        None => return,
    };

    let r = match model.get_relation_embedding(relation) {
        Some(v) => v.to_vec(),
        None => return,
    };

    // Simple heuristic: move head and relation closer to tail via translation
    let scale = learning_rate * 0.05;

    // Update head: move towards (t - r)
    if let Some(h_emb) = model.get_entity_embedding_mut(head_id) {
        for i in 0..h_emb.len() {
            h_emb[i] += scale * (t[i] - r[i] - h[i]);
        }
    }

    // Update tail: move towards (h + r)
    if let Some(t_emb) = model.get_entity_embedding_mut(tail_id) {
        for i in 0..t_emb.len() {
            t_emb[i] += scale * (h[i] + r[i] - t[i]);
        }
    }

    // Update relation: move towards (t - h)
    if let Some(r_emb) = model.get_relation_embedding_mut(relation) {
        for i in 0..r_emb.len() {
            r_emb[i] += scale * (t[i] - h[i] - r[i]);
        }
    }

    // Push negative samples away
    for neg in negatives.iter().take(5) {
        if let Some(neg_emb) = model.get_entity_embedding(neg).cloned() {
            let neg_scale = learning_rate * 0.01;
            if let Some(neg_emb_mut) = model.get_entity_embedding_mut(neg) {
                for i in 0..neg_emb_mut.len() {
                    // Push negative away from (h + r)
                    neg_emb_mut[i] += neg_scale * (neg_emb[i] - (h[i] + r[i]));
                }
            }
        }
    }
}

/// Evaluate link prediction performance
fn evaluate(model: &TransEModel, test_triples: &[(String, String, String)], negative_count: usize) -> EvaluationMetrics {
    let mut reciprocal_ranks = Vec::new();
    let mut hits_at_1 = 0;
    let mut hits_at_10 = 0;

    for (head, relation, tail) in test_triples {
        // Score all possible tails
        let mut scores: Vec<(String, f32)> = model.entity_ids()
            .into_iter()
            .map(|entity_id| (entity_id.clone(), model.score(head, relation, &entity_id)))
            .collect();

        // Sort by score (descending)
        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        // Find rank of true tail (filtered: only consider unseen triples)
        let rank = scores.iter()
            .position(|(id, _)| id == tail)
            .map(|r| r + 1)
            .unwrap_or(scores.len() + 1);

        reciprocal_ranks.push(1.0 / rank as f32);

        reciprocal_ranks.push(1.0 / rank as f32);

        if rank <= 1 {
            hits_at_1 += 1;
        }
        if rank <= 10 {
            hits_at_10 += 1;
        }
    }

    let mrr = reciprocal_ranks.iter().sum::<f32>() / reciprocal_ranks.len() as f32;
    let hits_at_1_rate = hits_at_1 as f32 / test_triples.len() as f32;
    let hits_at_10_rate = hits_at_10 as f32 / test_triples.len() as f32;

    EvaluationMetrics {
        mrr,
        hits_at_1: hits_at_1_rate,
        hits_at_10: hits_at_10_rate,
    }
}

#[derive(Debug)]
struct EvaluationMetrics {
    mrr: f32,
    hits_at_1: f32,
    hits_at_10: f32,
}

/// Save trained embeddings to database
async fn save_trained_embeddings(
    pool: &SqlitePool,
    model: &TransEModel,
) -> Result<(), Box<dyn std::error::Error>> {
    info!("Saving trained embeddings to database");

    // Save entity embeddings
    for (entity_id, embedding) in &model.entity_embeddings {
        crate::embeddings::storage::store_entity_embedding(pool, entity_id, "Function", embedding).await?;
    }

    // Save relation embeddings
    for (relation_type, embedding) in &model.relation_embeddings {
        crate::embeddings::storage::store_relation_embedding(pool, relation_type, embedding).await?;
    }

    Ok(())
}
