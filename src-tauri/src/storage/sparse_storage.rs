use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock as AsyncRwLock;

use crate::data::CellData;

/// Configuration for massive dataset handling
#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub chunk_size: usize,           // 10K cells per chunk
    pub memory_limit_mb: usize,      // 512MB limit
    pub compression: bool,           // Enable compression
    pub lazy_loading: bool,          // Lazy load chunks
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            chunk_size: 10000,
            memory_limit_mb: 512,
            compression: true,
            lazy_loading: true,
        }
    }
}

/// Chunk of cells for efficient storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellChunk {
    pub start_row: usize,
    pub end_row: usize,
    pub cells: BTreeMap<(usize, usize), CellData>,
    pub last_accessed: u64,
    pub dirty: bool,
}

impl CellChunk {
    pub fn new(start_row: usize, end_row: usize) -> Self {
        Self {
            start_row,
            end_row,
            cells: BTreeMap::new(),
            last_accessed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            dirty: false,
        }
    }

    pub fn contains(&self, row: usize) -> bool {
        row >= self.start_row && row <= self.end_row
    }

    pub fn get_cell(&mut self, row: usize, col: usize) -> Option<&CellData> {
        self.update_access_time();
        self.cells.get(&(row, col))
    }

    pub fn set_cell(&mut self, row: usize, col: usize, cell: CellData) {
        self.cells.insert((row, col), cell);
        self.dirty = true;
        self.update_access_time();
    }

    fn update_access_time(&mut self) {
        self.last_accessed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }

    pub fn memory_usage(&self) -> usize {
        std::mem::size_of::<Self>() + 
        self.cells.len() * std::mem::size_of::<((usize, usize), CellData)>()
    }
}

/// Advanced sparse storage for massive datasets
pub struct SparseStorage {
    chunks: Arc<RwLock<BTreeMap<usize, Arc<AsyncRwLock<CellChunk>>>>>,
    config: StorageConfig,
    memory_usage: Arc<RwLock<usize>>,
}

impl SparseStorage {
    pub fn new(config: StorageConfig) -> Self {
        Self {
            chunks: Arc::new(RwLock::new(BTreeMap::new())),
            config,
            memory_usage: Arc::new(RwLock::new(0)),
        }
    }

    fn get_chunk_id(&self, row: usize) -> usize {
        row / self.config.chunk_size
    }

    async fn get_or_create_chunk(&self, chunk_id: usize) -> Arc<AsyncRwLock<CellChunk>> {
        // Check if chunk exists
        {
            let chunks = self.chunks.read().unwrap();
            if let Some(chunk) = chunks.get(&chunk_id) {
                return chunk.clone();
            }
        }

        // Create new chunk
        let start_row = chunk_id * self.config.chunk_size;
        let end_row = start_row + self.config.chunk_size - 1;
        let new_chunk = Arc::new(AsyncRwLock::new(CellChunk::new(start_row, end_row)));

        {
            let mut chunks = self.chunks.write().unwrap();
            chunks.insert(chunk_id, new_chunk.clone());
        }

        self.check_memory_limit().await;
        new_chunk
    }

    async fn check_memory_limit(&self) {
        let current_memory = *self.memory_usage.read().unwrap();
        let limit_bytes = self.config.memory_limit_mb * 1024 * 1024;
        
        if current_memory > limit_bytes {
            self.evict_chunks().await;
        }
    }

    async fn evict_chunks(&self) {
        let chunks_to_evict = {
            let chunks = self.chunks.read().unwrap();
            let mut chunk_access: Vec<_> = chunks.iter()
                .map(|(id, chunk)| (*id, chunk.clone()))
                .collect();
            
            // Sort by last accessed time
            chunk_access.sort_by_key(|(_, chunk)| {
                if let Ok(guard) = chunk.try_read() {
                    guard.last_accessed
                } else {
                    0
                }
            });
            
            // Take oldest 25%
            chunk_access.into_iter()
                .take(chunks.len() / 4)
                .map(|(id, _)| id)
                .collect::<Vec<_>>()
        };

        for chunk_id in chunks_to_evict {
            let chunk = {
                let mut chunks = self.chunks.write().unwrap();
                chunks.remove(&chunk_id)
            };

            if let Some(chunk) = chunk {
                let chunk_guard = chunk.read().await;
                let chunk_memory = chunk_guard.memory_usage();
                
                let mut memory_usage = self.memory_usage.write().unwrap();
                *memory_usage = memory_usage.saturating_sub(chunk_memory);
            }
        }
    }

    pub async fn get_cell(&self, row: usize, col: usize) -> Option<CellData> {
        let chunk_id = self.get_chunk_id(row);
        let chunk = self.get_or_create_chunk(chunk_id).await;
        
        let mut chunk_guard = chunk.write().await;
        chunk_guard.get_cell(row, col).cloned()
    }

    pub async fn set_cell(&self, row: usize, col: usize, cell: CellData) {
        let chunk_id = self.get_chunk_id(row);
        let chunk = self.get_or_create_chunk(chunk_id).await;
        
        let mut chunk_guard = chunk.write().await;
        let old_memory = chunk_guard.memory_usage();
        
        chunk_guard.set_cell(row, col, cell);
        
        let new_memory = chunk_guard.memory_usage();
        let mut memory_usage = self.memory_usage.write().unwrap();
        *memory_usage = memory_usage.saturating_sub(old_memory) + new_memory;
    }

    pub async fn get_range(&self, start_row: usize, end_row: usize, start_col: usize, end_col: usize) -> Vec<CellData> {
        let mut result = Vec::new();
        
        let start_chunk = self.get_chunk_id(start_row);
        let end_chunk = self.get_chunk_id(end_row);
        
        for chunk_id in start_chunk..=end_chunk {
            let chunk = self.get_or_create_chunk(chunk_id).await;
            let chunk_guard = chunk.read().await;
            
            for ((row, col), cell) in &chunk_guard.cells {
                if *row >= start_row && *row <= end_row && 
                   *col >= start_col && *col <= end_col {
                    result.push(cell.clone());
                }
            }
        }
        
        result
    }

    pub async fn get_stats(&self) -> StorageStats {
        let chunks = self.chunks.read().unwrap();
        let memory_usage = *self.memory_usage.read().unwrap();
        
        let mut total_cells = 0;
        for chunk in chunks.values() {
            if let Ok(guard) = chunk.try_read() {
                total_cells += guard.cells.len();
            }
        }
        
        StorageStats {
            total_chunks: chunks.len(),
            total_cells,
            memory_usage_bytes: memory_usage,
            memory_limit_bytes: self.config.memory_limit_mb * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StorageStats {
    pub total_chunks: usize,
    pub total_cells: usize,
    pub memory_usage_bytes: usize,
    pub memory_limit_bytes: usize,
}
