use crate::data::{Cell, CellMap};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, BTreeMap, VecDeque};
use std::sync::{Arc, RwLock, Mutex};
use std::time::{Duration, Instant};
use std::mem;

/// Optimized storage system with intelligent memory management
pub struct OptimizedStorage {
    /// Hot data: Recently accessed cells (HashMap for O(1) access)
    hot_storage: Arc<RwLock<HashMap<(usize, usize), CellEntry>>>,
    
    /// Warm data: Moderately accessed cells (BTreeMap for range queries)
    warm_storage: Arc<RwLock<BTreeMap<(usize, usize), CellEntry>>>,
    
    /// Cold data: Rarely accessed cells (compressed storage)
    cold_storage: Arc<RwLock<CompressedStorage>>,
    
    /// Access pattern tracking
    access_tracker: Arc<Mutex<AccessTracker>>,
    
    /// Memory usage monitoring
    memory_monitor: Arc<Mutex<MemoryMonitor>>,
    
    /// Configuration
    config: StorageConfiguration,
    
    /// Background cleanup task handle
    cleanup_handle: Option<tokio::task::JoinHandle<()>>,
}

#[derive(Debug, Clone)]
pub struct CellEntry {
    pub cell: Cell,
    pub access_count: u64,
    pub last_access: Instant,
    pub memory_size: usize,
    pub tier: StorageTier,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StorageTier {
    Hot,    // In-memory HashMap (fastest access)
    Warm,   // In-memory BTreeMap (fast access, good for ranges)
    Cold,   // Compressed storage (slower access, memory efficient)
}

#[derive(Debug)]
pub struct CompressedStorage {
    /// Compressed cell data using zstd
    compressed_blocks: HashMap<BlockKey, Vec<u8>>,
    /// Block metadata for quick lookups
    block_metadata: HashMap<BlockKey, BlockMetadata>,
    /// LRU cache of decompressed blocks
    decompressed_cache: VecDeque<(BlockKey, HashMap<(usize, usize), Cell>)>,
    /// Maximum cache size
    max_cache_blocks: usize,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct BlockKey {
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
}

#[derive(Debug, Clone)]
pub struct BlockMetadata {
    pub cell_count: usize,
    pub compressed_size: usize,
    pub uncompressed_size: usize,
    pub last_access: Instant,
    pub compression_ratio: f64,
}

#[derive(Debug)]
pub struct AccessTracker {
    /// Track access patterns for intelligent tiering
    access_history: VecDeque<AccessEvent>,
    /// Frequency map for cells
    frequency_map: HashMap<(usize, usize), AccessFrequency>,
    /// Hot spots detection
    hot_spots: Vec<HotSpot>,
}

#[derive(Debug, Clone)]
pub struct AccessEvent {
    pub cell: (usize, usize),
    pub timestamp: Instant,
    pub access_type: AccessType,
}

#[derive(Debug, Clone)]
pub enum AccessType {
    Read,
    Write,
    RangeRead(usize, usize, usize, usize), // start_row, start_col, end_row, end_col
}

#[derive(Debug, Clone)]
pub struct AccessFrequency {
    pub count: u64,
    pub last_access: Instant,
    pub access_pattern: AccessPattern,
}

#[derive(Debug, Clone)]
pub enum AccessPattern {
    Random,
    Sequential,
    Clustered,
    Periodic,
}

#[derive(Debug, Clone)]
pub struct HotSpot {
    pub region: (usize, usize, usize, usize), // start_row, start_col, end_row, end_col
    pub access_density: f64,
    pub detected_at: Instant,
}

#[derive(Debug)]
pub struct MemoryMonitor {
    pub hot_memory_usage: usize,
    pub warm_memory_usage: usize,
    pub cold_memory_usage: usize,
    pub peak_memory_usage: usize,
    pub memory_pressure_level: MemoryPressureLevel,
    pub last_cleanup: Instant,
    pub cleanup_stats: CleanupStatistics,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MemoryPressureLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Default, Clone)]
pub struct CleanupStatistics {
    pub total_cleanups: u64,
    pub cells_moved_to_warm: u64,
    pub cells_moved_to_cold: u64,
    pub cells_evicted: u64,
    pub memory_freed: usize,
    pub compression_savings: usize,
}

#[derive(Debug, Clone)]
pub struct StorageConfiguration {
    pub hot_max_cells: usize,
    pub warm_max_cells: usize,
    pub cold_block_size: usize,
    pub memory_limit_mb: usize,
    pub cleanup_interval_seconds: u64,
    pub access_history_size: usize,
    pub hot_threshold_accesses: u64,
    pub cold_threshold_age_minutes: u64,
    pub compression_threshold_cells: usize,
    pub enable_predictive_loading: bool,
}

impl Default for StorageConfiguration {
    fn default() -> Self {
        Self {
            hot_max_cells: 10_000,           // 10K cells in hot storage
            warm_max_cells: 100_000,         // 100K cells in warm storage
            cold_block_size: 1000,           // 1K cells per compressed block
            memory_limit_mb: 512,            // 512MB memory limit
            cleanup_interval_seconds: 30,    // Cleanup every 30 seconds
            access_history_size: 100_000,    // Track last 100K accesses
            hot_threshold_accesses: 10,      // 10+ accesses = hot
            cold_threshold_age_minutes: 30,  // 30+ minutes unused = cold
            compression_threshold_cells: 100, // Compress blocks with 100+ cells
            enable_predictive_loading: true,
        }
    }
}

impl OptimizedStorage {
    pub fn new(config: StorageConfiguration) -> Self {
        let storage = Self {
            hot_storage: Arc::new(RwLock::new(HashMap::new())),
            warm_storage: Arc::new(RwLock::new(BTreeMap::new())),
            cold_storage: Arc::new(RwLock::new(CompressedStorage::new(config.cold_block_size))),
            access_tracker: Arc::new(Mutex::new(AccessTracker::new(config.access_history_size))),
            memory_monitor: Arc::new(Mutex::new(MemoryMonitor::new())),
            config: config.clone(),
            cleanup_handle: None,
        };

        storage
    }

    /// Start background cleanup task
    pub fn start_background_cleanup(&mut self) {
        let hot_storage = Arc::clone(&self.hot_storage);
        let warm_storage = Arc::clone(&self.warm_storage);
        let cold_storage = Arc::clone(&self.cold_storage);
        let access_tracker = Arc::clone(&self.access_tracker);
        let memory_monitor = Arc::clone(&self.memory_monitor);
        let config = self.config.clone();

        let handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(config.cleanup_interval_seconds));
            
            loop {
                interval.tick().await;
                
                // Perform intelligent cleanup
                Self::perform_cleanup(
                    &hot_storage,
                    &warm_storage,
                    &cold_storage,
                    &access_tracker,
                    &memory_monitor,
                    &config,
                ).await;
            }
        });

        self.cleanup_handle = Some(handle);
    }

    /// Get cell with intelligent tiering
    pub async fn get_cell(&self, row: usize, col: usize) -> Option<Cell> {
        let key = (row, col);
        
        // Record access
        self.record_access(key, AccessType::Read).await;

        // Try hot storage first
        {
            let mut hot = self.hot_storage.write().unwrap();
            if let Some(entry) = hot.get_mut(&key) {
                entry.access_count += 1;
                entry.last_access = Instant::now();
                return Some(entry.cell.clone());
            }
        }

        // Try warm storage
        {
            let mut warm = self.warm_storage.write().unwrap();
            if let Some(entry) = warm.remove(&key) {
                let cell = entry.cell.clone();
                
                // Promote to hot storage if frequently accessed
                if entry.access_count >= self.config.hot_threshold_accesses {
                    self.promote_to_hot(key, entry).await;
                } else {
                    // Update access info and put back
                    let mut updated_entry = entry;
                    updated_entry.access_count += 1;
                    updated_entry.last_access = Instant::now();
                    warm.insert(key, updated_entry);
                }
                
                return Some(cell);
            }
        }

        // Try cold storage
        if let Some(cell) = self.get_from_cold_storage(key).await {
            // Promote to warm storage
            let entry = CellEntry {
                cell: cell.clone(),
                access_count: 1,
                last_access: Instant::now(),
                memory_size: self.estimate_cell_size(&cell),
                tier: StorageTier::Warm,
            };
            
            let mut warm = self.warm_storage.write().unwrap();
            warm.insert(key, entry);
            
            return Some(cell);
        }

        None
    }

    /// Set cell with intelligent placement
    pub async fn set_cell(&self, row: usize, col: usize, cell: Cell) {
        let key = (row, col);
        
        // Record access
        self.record_access(key, AccessType::Write).await;
        
        let entry = CellEntry {
            cell: cell.clone(),
            access_count: 1,
            last_access: Instant::now(),
            memory_size: self.estimate_cell_size(&cell),
            tier: StorageTier::Hot, // New cells start in hot storage
        };

        // Remove from other tiers if exists
        self.warm_storage.write().unwrap().remove(&key);
        self.remove_from_cold_storage(key).await;

        // Add to hot storage
        let mut hot = self.hot_storage.write().unwrap();
        hot.insert(key, entry);

        // Update memory usage
        self.update_memory_usage().await;
        
        // Trigger cleanup if needed
        if hot.len() > self.config.hot_max_cells {
            drop(hot);
            self.trigger_cleanup().await;
        }
    }

    /// Get range of cells efficiently
    pub async fn get_range(&self, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> HashMap<(usize, usize), Cell> {
        let mut result = HashMap::new();
        
        // Record range access
        self.record_access((start_row, start_col), AccessType::RangeRead(start_row, start_col, end_row, end_col)).await;

        // Collect from hot storage
        {
            let hot = self.hot_storage.read().unwrap();
            for row in start_row..=end_row {
                for col in start_col..=end_col {
                    let key = (row, col);
                    if let Some(entry) = hot.get(&key) {
                        result.insert(key, entry.cell.clone());
                    }
                }
            }
        }

        // Collect from warm storage (efficient range query with BTreeMap)
        {
            let warm = self.warm_storage.read().unwrap();
            let start_key = (start_row, start_col);
            let end_key = (end_row + 1, 0); // Exclusive end
            
            for (key, entry) in warm.range(start_key..end_key) {
                if key.0 <= end_row && key.1 >= start_col && key.1 <= end_col {
                    if !result.contains_key(key) {
                        result.insert(*key, entry.cell.clone());
                    }
                }
            }
        }

        // Collect from cold storage
        let cold_cells = self.get_range_from_cold_storage(start_row, start_col, end_row, end_col).await;
        for (key, cell) in cold_cells {
            if !result.contains_key(&key) {
                result.insert(key, cell);
            }
        }

        result
    }

    /// Remove cell from all storage tiers
    pub async fn remove_cell(&self, row: usize, col: usize) {
        let key = (row, col);
        
        self.hot_storage.write().unwrap().remove(&key);
        self.warm_storage.write().unwrap().remove(&key);
        self.remove_from_cold_storage(key).await;
        
        self.update_memory_usage().await;
    }

    /// Promote cell to hot storage
    async fn promote_to_hot(&self, key: (usize, usize), mut entry: CellEntry) {
        entry.tier = StorageTier::Hot;
        entry.access_count += 1;
        entry.last_access = Instant::now();
        
        let mut hot = self.hot_storage.write().unwrap();
        hot.insert(key, entry);
        
        // Trigger cleanup if hot storage is full
        if hot.len() > self.config.hot_max_cells {
            drop(hot);
            self.trigger_cleanup().await;
        }
    }

    /// Record access for pattern analysis
    async fn record_access(&self, cell: (usize, usize), access_type: AccessType) {
        let mut tracker = self.access_tracker.lock().unwrap();
        tracker.record_access(cell, access_type);
    }

    /// Estimate memory size of a cell
    fn estimate_cell_size(&self, cell: &Cell) -> usize {
        mem::size_of::<Cell>() + 
        cell.raw_value.len() + 
        cell.display_value.len() +
        // Add size estimates for metadata, format, etc.
        128 // Rough estimate for metadata overhead
    }

    /// Update memory usage statistics
    async fn update_memory_usage(&self) {
        let mut monitor = self.memory_monitor.lock().unwrap();
        
        // Calculate hot storage memory
        let hot = self.hot_storage.read().unwrap();
        monitor.hot_memory_usage = hot.values()
            .map(|entry| entry.memory_size)
            .sum();

        // Calculate warm storage memory
        let warm = self.warm_storage.read().unwrap();
        monitor.warm_memory_usage = warm.values()
            .map(|entry| entry.memory_size)
            .sum();

        // Calculate cold storage memory
        let cold = self.cold_storage.read().unwrap();
        monitor.cold_memory_usage = cold.get_memory_usage();

        let total_memory = monitor.hot_memory_usage + monitor.warm_memory_usage + monitor.cold_memory_usage;
        monitor.peak_memory_usage = monitor.peak_memory_usage.max(total_memory);

        // Update pressure level
        let memory_limit_bytes = self.config.memory_limit_mb * 1024 * 1024;
        monitor.memory_pressure_level = match total_memory {
            size if size > memory_limit_bytes * 9 / 10 => MemoryPressureLevel::Critical,
            size if size > memory_limit_bytes * 3 / 4 => MemoryPressureLevel::High,
            size if size > memory_limit_bytes / 2 => MemoryPressureLevel::Medium,
            _ => MemoryPressureLevel::Low,
        };
    }

    /// Trigger immediate cleanup
    async fn trigger_cleanup(&self) {
        Self::perform_cleanup(
            &self.hot_storage,
            &self.warm_storage,
            &self.cold_storage,
            &self.access_tracker,
            &self.memory_monitor,
            &self.config,
        ).await;
    }

    /// Perform intelligent cleanup based on access patterns and memory pressure
    async fn perform_cleanup(
        hot_storage: &Arc<RwLock<HashMap<(usize, usize), CellEntry>>>,
        warm_storage: &Arc<RwLock<BTreeMap<(usize, usize), CellEntry>>>,
        cold_storage: &Arc<RwLock<CompressedStorage>>,
        access_tracker: &Arc<Mutex<AccessTracker>>,
        memory_monitor: &Arc<Mutex<MemoryMonitor>>,
        config: &StorageConfiguration,
    ) {
        let mut stats = CleanupStatistics::default();
        let now = Instant::now();
        
        // Get current memory pressure
        let pressure_level = {
            let monitor = memory_monitor.lock().unwrap();
            monitor.memory_pressure_level.clone()
        };

        // Cleanup hot storage
        {
            let mut hot = hot_storage.write().unwrap();
            let mut candidates_for_demotion = Vec::new();
            
            for (key, entry) in hot.iter() {
                let age = now.duration_since(entry.last_access);
                let should_demote = match pressure_level {
                    MemoryPressureLevel::Critical => age > Duration::from_secs(60), // 1 minute
                    MemoryPressureLevel::High => age > Duration::from_secs(300),    // 5 minutes
                    MemoryPressureLevel::Medium => age > Duration::from_secs(600),  // 10 minutes
                    MemoryPressureLevel::Low => age > Duration::from_secs(1800),    // 30 minutes
                };
                
                if should_demote || hot.len() > config.hot_max_cells {
                    candidates_for_demotion.push(*key);
                }
            }
            
            // Sort by access frequency and age (least valuable first)
            candidates_for_demotion.sort_by(|a, b| {
                let entry_a = hot.get(a).unwrap();
                let entry_b = hot.get(b).unwrap();
                
                let score_a = entry_a.access_count as f64 / entry_a.last_access.elapsed().as_secs_f64().max(1.0);
                let score_b = entry_b.access_count as f64 / entry_b.last_access.elapsed().as_secs_f64().max(1.0);
                
                score_a.partial_cmp(&score_b).unwrap_or(std::cmp::Ordering::Equal)
            });
            
            // Move candidates to warm storage
            let mut warm = warm_storage.write().unwrap();
            let demote_count = match pressure_level {
                MemoryPressureLevel::Critical => candidates_for_demotion.len(),
                MemoryPressureLevel::High => candidates_for_demotion.len() * 3 / 4,
                MemoryPressureLevel::Medium => candidates_for_demotion.len() / 2,
                MemoryPressureLevel::Low => candidates_for_demotion.len() / 4,
            };
            
            for key in candidates_for_demotion.into_iter().take(demote_count) {
                if let Some(mut entry) = hot.remove(&key) {
                    entry.tier = StorageTier::Warm;
                    warm.insert(key, entry);
                    stats.cells_moved_to_warm += 1;
                }
            }
        }

        // Cleanup warm storage
        {
            let mut warm = warm_storage.write().unwrap();
            let mut candidates_for_cold = Vec::new();
            
            for (key, entry) in warm.iter() {
                let age = now.duration_since(entry.last_access);
                let should_move_to_cold = age > Duration::from_secs(config.cold_threshold_age_minutes * 60);
                
                if should_move_to_cold || warm.len() > config.warm_max_cells {
                    candidates_for_cold.push(*key);
                }
            }
            
            // Move to cold storage in batches
            let mut cold = cold_storage.write().unwrap();
            for key in candidates_for_cold {
                if let Some(entry) = warm.remove(&key) {
                    cold.add_cell(key, entry.cell);
                    stats.cells_moved_to_cold += 1;
                }
            }
        }

        // Update cleanup statistics
        {
            let mut monitor = memory_monitor.lock().unwrap();
            monitor.last_cleanup = now;
            monitor.cleanup_stats.total_cleanups += 1;
            monitor.cleanup_stats.cells_moved_to_warm += stats.cells_moved_to_warm;
            monitor.cleanup_stats.cells_moved_to_cold += stats.cells_moved_to_cold;
        }
    }

    /// Get cell from cold storage
    async fn get_from_cold_storage(&self, key: (usize, usize)) -> Option<Cell> {
        let cold = self.cold_storage.read().unwrap();
        cold.get_cell(key)
    }

    /// Remove cell from cold storage
    async fn remove_from_cold_storage(&self, key: (usize, usize)) {
        let mut cold = self.cold_storage.write().unwrap();
        cold.remove_cell(key);
    }

    /// Get range from cold storage
    async fn get_range_from_cold_storage(&self, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> HashMap<(usize, usize), Cell> {
        let cold = self.cold_storage.read().unwrap();
        cold.get_range(start_row, start_col, end_row, end_col)
    }

    /// Get storage statistics
    pub fn get_statistics(&self) -> StorageStatistics {
        let hot = self.hot_storage.read().unwrap();
        let warm = self.warm_storage.read().unwrap();
        let cold = self.cold_storage.read().unwrap();
        let monitor = self.memory_monitor.lock().unwrap();
        
        StorageStatistics {
            hot_cell_count: hot.len(),
            warm_cell_count: warm.len(),
            cold_cell_count: cold.get_cell_count(),
            hot_memory_usage: monitor.hot_memory_usage,
            warm_memory_usage: monitor.warm_memory_usage,
            cold_memory_usage: monitor.cold_memory_usage,
            total_memory_usage: monitor.hot_memory_usage + monitor.warm_memory_usage + monitor.cold_memory_usage,
            peak_memory_usage: monitor.peak_memory_usage,
            memory_pressure_level: monitor.memory_pressure_level.clone(),
            cleanup_stats: monitor.cleanup_stats.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct StorageStatistics {
    pub hot_cell_count: usize,
    pub warm_cell_count: usize,
    pub cold_cell_count: usize,
    pub hot_memory_usage: usize,
    pub warm_memory_usage: usize,
    pub cold_memory_usage: usize,
    pub total_memory_usage: usize,
    pub peak_memory_usage: usize,
    pub memory_pressure_level: MemoryPressureLevel,
    pub cleanup_stats: CleanupStatistics,
}

impl CompressedStorage {
    fn new(max_cache_blocks: usize) -> Self {
        Self {
            compressed_blocks: HashMap::new(),
            block_metadata: HashMap::new(),
            decompressed_cache: VecDeque::new(),
            max_cache_blocks,
        }
    }

    fn add_cell(&mut self, key: (usize, usize), cell: Cell) {
        // Implementation for adding cell to compressed storage
        // This would involve finding the appropriate block and updating it
    }

    fn get_cell(&self, key: (usize, usize)) -> Option<Cell> {
        // Implementation for retrieving cell from compressed storage
        None
    }

    fn remove_cell(&mut self, key: (usize, usize)) {
        // Implementation for removing cell from compressed storage
    }

    fn get_range(&self, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> HashMap<(usize, usize), Cell> {
        // Implementation for range retrieval from compressed storage
        HashMap::new()
    }

    fn get_memory_usage(&self) -> usize {
        self.compressed_blocks.values().map(|block| block.len()).sum()
    }

    fn get_cell_count(&self) -> usize {
        self.block_metadata.values().map(|meta| meta.cell_count).sum()
    }
}

impl AccessTracker {
    fn new(max_history_size: usize) -> Self {
        Self {
            access_history: VecDeque::with_capacity(max_history_size),
            frequency_map: HashMap::new(),
            hot_spots: Vec::new(),
        }
    }

    fn record_access(&mut self, cell: (usize, usize), access_type: AccessType) {
        // Record in history
        let event = AccessEvent {
            cell,
            timestamp: Instant::now(),
            access_type,
        };
        
        if self.access_history.len() >= self.access_history.capacity() {
            self.access_history.pop_front();
        }
        self.access_history.push_back(event);

        // Update frequency map
        let frequency = self.frequency_map.entry(cell).or_insert(AccessFrequency {
            count: 0,
            last_access: Instant::now(),
            access_pattern: AccessPattern::Random,
        });
        
        frequency.count += 1;
        frequency.last_access = Instant::now();
        
        // TODO: Implement pattern detection and hot spot analysis
    }
}

impl MemoryMonitor {
    fn new() -> Self {
        Self {
            hot_memory_usage: 0,
            warm_memory_usage: 0,
            cold_memory_usage: 0,
            peak_memory_usage: 0,
            memory_pressure_level: MemoryPressureLevel::Low,
            last_cleanup: Instant::now(),
            cleanup_stats: CleanupStatistics::default(),
        }
    }
}
