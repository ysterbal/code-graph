//! Embedding storage layer for persisting entity and relation embeddings to SQLite

use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use tracing::{debug, info};

/// Relation embedding metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationMetadata {
    pub relation_type: String,
    pub dimension: usize,
}

/// Initialize embeddings schema in database
pub async fn init_embeddings_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    info!("Initializing embeddings database schema");

    // Entity embeddings metadata table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS entity_embeddings (
            id TEXT PRIMARY KEY,
            embedding_type TEXT NOT NULL,
            dimension INTEGER NOT NULL DEFAULT 128,
            created_at INTEGER DEFAULT (strftime('%s', 'now')),
            updated_at INTEGER DEFAULT (strftime('%s', 'now'))
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Embedding vectors stored as individual rows for easier querying
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS embedding_vectors (
            entity_id TEXT NOT NULL,
            vector_index INTEGER NOT NULL,
            value REAL NOT NULL,
            PRIMARY KEY (entity_id, vector_index),
            FOREIGN KEY (entity_id) REFERENCES entity_embeddings(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Relation embeddings as BLOBs for efficiency
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS relation_embeddings (
            relation_type TEXT PRIMARY KEY,
            dimension INTEGER NOT NULL DEFAULT 64,
            embedding BLOB NOT NULL
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Training session tracking
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS training_sessions (
            id TEXT PRIMARY KEY,
            started_at INTEGER NOT NULL,
            completed_at INTEGER,
            loss_value REAL,
            mrr_score REAL,
            hits_at_1 REAL,
            hits_at_10 REAL,
            model_config TEXT
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Link prediction results
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS link_predictions (
            head_entity TEXT NOT NULL,
            relation_type TEXT NOT NULL,
            tail_entity TEXT NOT NULL,
            score REAL NOT NULL,
            is_correct INTEGER DEFAULT 0,
            predicted_at INTEGER DEFAULT (strftime('%s', 'now')),
            PRIMARY KEY (head_entity, relation_type, tail_entity)
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Indexes for efficient queries
    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_embedding_vectors_entity 
        ON embedding_vectors(entity_id);
        
        CREATE INDEX IF NOT EXISTS idx_link_predictions_score 
        ON link_predictions(score DESC);
        
        CREATE INDEX IF NOT EXISTS idx_entity_embeddings_type 
        ON entity_embeddings(embedding_type);
        "#,
    )
    .execute(pool)
    .await?;

    info!("Embeddings schema initialized successfully");
    Ok(())
}

/// Store entity embedding in database
pub async fn store_entity_embedding(
    pool: &SqlitePool,
    entity_id: &str,
    entity_type: &str,
    vector: &[f32],
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("Storing embedding for entity: {}", entity_id);

    let mut tx = pool.begin().await?;

    // Insert or update entity metadata
    sqlx::query(
        r#"
        INSERT INTO entity_embeddings (id, embedding_type, dimension) 
        VALUES (?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            embedding_type = excluded.embedding_type,
            dimension = excluded.dimension,
            updated_at = strftime('%s', 'now')
        "#,
    )
    .bind(entity_id)
    .bind(entity_type)
    .bind(vector.len() as i64)
    .execute(&mut *tx)
    .await?;

    // Store vector values
    for (index, &value) in vector.iter().enumerate() {
        sqlx::query(
            r#"
            INSERT INTO embedding_vectors (entity_id, vector_index, value) 
            VALUES (?, ?, ?)
            ON CONFLICT(entity_id, vector_index) DO UPDATE SET
                value = excluded.value,
                entity_id = entity_id  -- No-op, just triggers update
            "#,
        )
        .bind(entity_id)
        .bind(index as i64)
        .bind(value)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

/// Retrieve entity embedding from database
pub async fn get_entity_embedding(
    pool: &SqlitePool,
    entity_id: &str,
) -> Result<Option<Vec<f32>>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT vector_index, value FROM embedding_vectors 
        WHERE entity_id = ? ORDER BY vector_index ASC
        "#,
    )
    .bind(entity_id)
    .fetch_all(pool)
    .await?;

    if rows.is_empty() {
        return Ok(None);
    }

    // Determine dimension from row count
    let dimension = rows.len();
    let mut embedding = vec![0.0f32; dimension];

    for row in rows {
        let index: i64 = row.try_get("vector_index")?;
        let value: f32 = row.try_get("value")?;
        embedding[index as usize] = value;
    }

    Ok(Some(embedding))
}

/// Store relation embedding as BLOB
pub async fn store_relation_embedding(
    pool: &SqlitePool,
    relation_type: &str,
    vector: &[f32],
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("Storing embedding for relation: {}", relation_type);

    // Convert vector to bytes (BLOB)
    let bytes: Vec<u8> = unsafe {
        std::slice::from_raw_parts(
            vector.as_ptr() as *const u8,
            vector.len() * std::mem::size_of::<f32>(),
        )
        .to_vec()
    };

    sqlx::query(
        r#"
        INSERT INTO relation_embeddings (relation_type, dimension, embedding) 
        VALUES (?, ?, ?)
        ON CONFLICT(relation_type) DO UPDATE SET
            dimension = excluded.dimension,
            embedding = excluded.embedding
        "#,
    )
    .bind(relation_type)
    .bind(vector.len() as i64)
    .bind(bytes)
    .execute(pool)
    .await?;

    Ok(())
}

/// Retrieve relation embedding from database
pub async fn get_relation_embedding(
    pool: &SqlitePool,
    relation_type: &str,
) -> Result<Option<Vec<f32>>, sqlx::Error> {
    let row = sqlx::query("SELECT embedding FROM relation_embeddings WHERE relation_type = ?")
        .bind(relation_type)
        .fetch_optional(pool)
        .await?;

    if let Some(r) = row {
        let bytes: Vec<u8> = r.try_get("embedding")?;
        let len = bytes.len() / std::mem::size_of::<f32>();
        
        // Convert bytes to Vec<f32>
        let vector = unsafe {
            std::slice::from_raw_parts(
                bytes.as_ptr() as *const f32,
                len,
            )
        }.to_vec();

        Ok(Some(vector))
    } else {
        Ok(None)
    }
}

/// Get all entity embeddings from database
pub async fn get_all_entity_embeddings(
    pool: &SqlitePool,
) -> Result<Vec<(String, String, Vec<f32>)>, sqlx::Error> {
    // Get unique entities with their types
    let entities = sqlx::query(
        "SELECT DISTINCT id, embedding_type FROM entity_embeddings"
    )
    .fetch_all(pool)
    .await?;

    let mut result = Vec::new();

    for entity in entities {
        let entity_id: String = entity.try_get("id")?;
        let embedding_type: String = entity.try_get("embedding_type")?;

        if let Some(vec) = get_entity_embedding(pool, &entity_id).await? {
            result.push((entity_id, embedding_type, vec));
        }
    }

    Ok(result)
}



/// Delete entity embeddings from database
pub async fn delete_entity_embedding(
    pool: &SqlitePool,
    entity_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM embedding_vectors WHERE entity_id = ?")
        .bind(entity_id)
        .execute(pool)
        .await?;

    sqlx::query("DELETE FROM entity_embeddings WHERE id = ?")
        .bind(entity_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Clear all embeddings (for retraining)
pub async fn clear_all_embeddings(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    info!("Clearing all embeddings from database");

    sqlx::query("DELETE FROM link_predictions").execute(pool).await?;
    sqlx::query("DELETE FROM training_sessions").execute(pool).await?;
    sqlx::query("DELETE FROM relation_embeddings").execute(pool).await?;
    sqlx::query("DELETE FROM embedding_vectors").execute(pool).await?;
    sqlx::query("DELETE FROM entity_embeddings").execute(pool).await?;

    Ok(())
}

/// Save training session results
pub async fn save_training_session(
    pool: &SqlitePool,
    session_id: &str,
    metrics: &TrainingMetrics,
    model_config: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO training_sessions 
        (id, started_at, completed_at, loss_value, mrr_score, hits_at_1, hits_at_10, model_config)
        VALUES (?, strftime('%s', 'now'), strftime('%s', 'now'), ?, ?, ?, ?, ?)
        "#,
    )
    .bind(session_id)
    .bind(metrics.loss_history.last().copied().unwrap_or(0.0))
    .bind(metrics.mrr_score)
    .bind(metrics.hits_at_1)
    .bind(metrics.hits_at_10)
    .bind(model_config)
    .execute(pool)
    .await?;

    Ok(())
}

#[derive(Debug, Clone)]
pub struct TrainingMetrics {
    pub loss_history: Vec<f32>,
    pub mrr_score: f32,
    pub hits_at_1: f32,
    pub hits_at_10: f32,
}
