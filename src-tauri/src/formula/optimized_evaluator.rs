use super::error::FormulaError;
use super::functions::FunctionRegistry;
use super::parser::{CellReference, Operator, Token};
use super::value::CellValue;
use super::dependency::DependencyGraph;
use crate::data::{Sheet, CellMap};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use rayon::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExprNode {
    Number(f64),
    String(String),
    Boolean(bool),
    CellRef(CellReference),
    SheetCellRef(String, CellReference),
    Range(CellReference, CellReference),
    SheetRange(String, CellReference, CellReference),
    NamedRange(String),
    ArrayLiteral(Vec<ExprNode>),
    BinaryOp {
        op: Operator,
        left: Box<ExprNode>,
        right: Box<ExprNode>,
    },
    UnaryOp {
        op: Operator,
        operand: Box<ExprNode>,
    },
    FunctionCall {
        name: String,
        args: Vec<ExprNode>,
    },
    Error(FormulaError),
}

#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub value: CellValue,
    pub timestamp: Instant,
    pub dependencies: HashSet<String>,
    pub access_count: u64,
    pub computation_time: Duration,
}

#[derive(Debug, Clone)]
pub enum CalculationStatus {
    Clean,
    Dirty,
    InProgress,
    Error(String),
    Cached(Instant),
}

pub struct OptimizedEvaluator {
    tokens: Vec<Token>,
    position: usize,
    functions: FunctionRegistry,
    
    // Multi-level caching system
    l1_cache: Arc<RwLock<HashMap<String, CacheEntry>>>, // Hot data cache (LRU)
    l2_cache: Arc<RwLock<HashMap<String, CacheEntry>>>, // Warm data cache (LFU)
    l3_cache: Arc<RwLock<HashMap<String, CacheEntry>>>, // Cold data cache (FIFO)
    
    // Cache statistics and management
    cache_stats: Arc<Mutex<CacheStatistics>>,
    cache_config: CacheConfiguration,
    
    // Dependency tracking for intelligent invalidation
    dependency_graph: Arc<RwLock<DependencyGraph>>,
    calculation_status: Arc<RwLock<HashMap<String, CalculationStatus>>>,
    
    // Async computation management
    computation_queue: Arc<Mutex<VecDeque<ComputationTask>>>,
    worker_pool: Arc<rayon::ThreadPool>,
    
    // Performance monitoring
    performance_metrics: Arc<Mutex<PerformanceMetrics>>,
}

#[derive(Debug, Clone)]
pub struct CacheConfiguration {
    pub l1_max_size: usize,
    pub l2_max_size: usize,
    pub l3_max_size: usize,
    pub ttl_seconds: u64,
    pub max_computation_time: Duration,
    pub enable_predictive_caching: bool,
    pub cache_hit_threshold: u64,
}

#[derive(Debug, Default)]
pub struct CacheStatistics {
    pub l1_hits: u64,
    pub l1_misses: u64,
    pub l2_hits: u64,
    pub l2_misses: u64,
    pub l3_hits: u64,
    pub l3_misses: u64,
    pub evictions: u64,
    pub invalidations: u64,
    pub total_computations: u64,
    pub avg_computation_time: Duration,
}

#[derive(Debug)]
pub struct ComputationTask {
    pub cell_key: String,
    pub expression: ExprNode,
    pub priority: TaskPriority,
    pub dependencies: HashSet<String>,
    pub created_at: Instant,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Default)]
pub struct PerformanceMetrics {
    pub total_evaluations: u64,
    pub cache_hit_rate: f64,
    pub avg_evaluation_time: Duration,
    pub peak_memory_usage: usize,
    pub concurrent_evaluations: u32,
    pub queue_length: usize,
}

impl Default for CacheConfiguration {
    fn default() -> Self {
        Self {
            l1_max_size: 1000,      // Hot cache: 1K entries
            l2_max_size: 10000,     // Warm cache: 10K entries  
            l3_max_size: 100000,    // Cold cache: 100K entries
            ttl_seconds: 300,       // 5 minutes TTL
            max_computation_time: Duration::from_millis(1000), // 1 second max
            enable_predictive_caching: true,
            cache_hit_threshold: 5, // Cache after 5 accesses
        }
    }
}

impl OptimizedEvaluator {
    pub fn new(tokens: Vec<Token>) -> Self {
        let worker_pool = Arc::new(
            rayon::ThreadPoolBuilder::new()
                .num_threads(num_cpus::get().min(8)) // Limit to 8 threads max
                .thread_name(|i| format!("formula-worker-{}", i))
                .build()
                .expect("Failed to create thread pool")
        );

        Self {
            tokens,
            position: 0,
            functions: FunctionRegistry::new(),
            l1_cache: Arc::new(RwLock::new(HashMap::new())),
            l2_cache: Arc::new(RwLock::new(HashMap::new())),
            l3_cache: Arc::new(RwLock::new(HashMap::new())),
            cache_stats: Arc::new(Mutex::new(CacheStatistics::default())),
            cache_config: CacheConfiguration::default(),
            dependency_graph: Arc::new(RwLock::new(DependencyGraph::new())),
            calculation_status: Arc::new(RwLock::new(HashMap::new())),
            computation_queue: Arc::new(Mutex::new(VecDeque::new())),
            worker_pool,
            performance_metrics: Arc::new(Mutex::new(PerformanceMetrics::default())),
        }
    }

    /// Evaluate expression with intelligent caching
    pub async fn evaluate_async(&mut self, cell_key: &str, expr: &ExprNode, sheet: &Sheet) -> Result<CellValue, FormulaError> {
        let start_time = Instant::now();
        
        // Check cache hierarchy (L1 -> L2 -> L3)
        if let Some(cached_value) = self.get_from_cache(cell_key).await {
            self.update_cache_stats(true, start_time.elapsed()).await;
            return Ok(cached_value);
        }

        // Check if already being computed (circular reference detection)
        {
            let status = self.calculation_status.read().unwrap();
            if let Some(CalculationStatus::InProgress) = status.get(cell_key) {
                return Err(FormulaError::CircularReference(cell_key.to_string()));
            }
        }

        // Mark as in progress
        {
            let mut status = self.calculation_status.write().unwrap();
            status.insert(cell_key.to_string(), CalculationStatus::InProgress);
        }

        // Perform computation
        let result = self.compute_expression(expr, sheet).await;
        let computation_time = start_time.elapsed();

        // Update status and cache result
        match &result {
            Ok(value) => {
                self.cache_result(cell_key, value.clone(), computation_time).await;
                let mut status = self.calculation_status.write().unwrap();
                status.insert(cell_key.to_string(), CalculationStatus::Cached(Instant::now()));
            }
            Err(error) => {
                let mut status = self.calculation_status.write().unwrap();
                status.insert(cell_key.to_string(), CalculationStatus::Error(error.to_string()));
            }
        }

        self.update_cache_stats(false, computation_time).await;
        result
    }

    /// Get value from cache hierarchy
    async fn get_from_cache(&self, cell_key: &str) -> Option<CellValue> {
        // Try L1 cache (hot data)
        {
            let mut l1 = self.l1_cache.write().unwrap();
            if let Some(entry) = l1.get_mut(cell_key) {
                if !self.is_cache_entry_expired(entry) {
                    entry.access_count += 1;
                    let mut stats = self.cache_stats.lock().unwrap();
                    stats.l1_hits += 1;
                    return Some(entry.value.clone());
                } else {
                    l1.remove(cell_key);
                }
            }
        }

        // Try L2 cache (warm data)
        {
            let mut l2 = self.l2_cache.write().unwrap();
            if let Some(entry) = l2.get_mut(cell_key) {
                if !self.is_cache_entry_expired(entry) {
                    entry.access_count += 1;
                    let mut stats = self.cache_stats.lock().unwrap();
                    stats.l2_hits += 1;
                    
                    // Promote to L1 if frequently accessed
                    if entry.access_count > self.cache_config.cache_hit_threshold {
                        let promoted_entry = entry.clone();
                        l2.remove(cell_key);
                        drop(l2);
                        
                        let mut l1 = self.l1_cache.write().unwrap();
                        self.ensure_cache_capacity(&mut l1, self.cache_config.l1_max_size);
                        l1.insert(cell_key.to_string(), promoted_entry.clone());
                        return Some(promoted_entry.value);
                    }
                    
                    return Some(entry.value.clone());
                } else {
                    l2.remove(cell_key);
                }
            }
        }

        // Try L3 cache (cold data)
        {
            let mut l3 = self.l3_cache.write().unwrap();
            if let Some(entry) = l3.get_mut(cell_key) {
                if !self.is_cache_entry_expired(entry) {
                    entry.access_count += 1;
                    let mut stats = self.cache_stats.lock().unwrap();
                    stats.l3_hits += 1;
                    
                    // Promote to L2 if accessed
                    let promoted_entry = entry.clone();
                    l3.remove(cell_key);
                    drop(l3);
                    
                    let mut l2 = self.l2_cache.write().unwrap();
                    self.ensure_cache_capacity(&mut l2, self.cache_config.l2_max_size);
                    l2.insert(cell_key.to_string(), promoted_entry.clone());
                    return Some(promoted_entry.value);
                } else {
                    l3.remove(cell_key);
                }
            }
        }

        // Update miss statistics
        let mut stats = self.cache_stats.lock().unwrap();
        stats.l1_misses += 1;
        stats.l2_misses += 1;
        stats.l3_misses += 1;
        
        None
    }

    /// Cache computation result with intelligent placement
    async fn cache_result(&self, cell_key: &str, value: CellValue, computation_time: Duration) {
        let entry = CacheEntry {
            value,
            timestamp: Instant::now(),
            dependencies: HashSet::new(), // TODO: Extract from expression
            access_count: 1,
            computation_time,
        };

        // Place in appropriate cache level based on computation cost
        if computation_time > Duration::from_millis(100) {
            // Expensive computation -> L1 cache
            let mut l1 = self.l1_cache.write().unwrap();
            self.ensure_cache_capacity(&mut l1, self.cache_config.l1_max_size);
            l1.insert(cell_key.to_string(), entry);
        } else if computation_time > Duration::from_millis(10) {
            // Moderate computation -> L2 cache
            let mut l2 = self.l2_cache.write().unwrap();
            self.ensure_cache_capacity(&mut l2, self.cache_config.l2_max_size);
            l2.insert(cell_key.to_string(), entry);
        } else {
            // Quick computation -> L3 cache
            let mut l3 = self.l3_cache.write().unwrap();
            self.ensure_cache_capacity(&mut l3, self.cache_config.l3_max_size);
            l3.insert(cell_key.to_string(), entry);
        }
    }

    /// Ensure cache doesn't exceed capacity using intelligent eviction
    fn ensure_cache_capacity(&self, cache: &mut HashMap<String, CacheEntry>, max_size: usize) {
        if cache.len() >= max_size {
            // Find least valuable entries to evict
            let mut entries: Vec<_> = cache.iter().collect();
            
            // Sort by value score (access_count / age)
            entries.sort_by(|a, b| {
                let score_a = a.1.access_count as f64 / a.1.timestamp.elapsed().as_secs_f64().max(1.0);
                let score_b = b.1.access_count as f64 / b.1.timestamp.elapsed().as_secs_f64().max(1.0);
                score_a.partial_cmp(&score_b).unwrap_or(std::cmp::Ordering::Equal)
            });

            // Remove bottom 25% of entries
            let remove_count = (max_size / 4).max(1);
            for (key, _) in entries.iter().take(remove_count) {
                cache.remove(*key);
            }

            let mut stats = self.cache_stats.lock().unwrap();
            stats.evictions += remove_count as u64;
        }
    }

    /// Check if cache entry has expired
    fn is_cache_entry_expired(&self, entry: &CacheEntry) -> bool {
        entry.timestamp.elapsed() > Duration::from_secs(self.cache_config.ttl_seconds)
    }

    /// Compute expression with parallel processing for ranges
    async fn compute_expression(&mut self, expr: &ExprNode, sheet: &Sheet) -> Result<CellValue, FormulaError> {
        match expr {
            ExprNode::Number(n) => Ok(CellValue::Number(*n)),
            ExprNode::String(s) => Ok(CellValue::String(s.clone())),
            ExprNode::Boolean(b) => Ok(CellValue::Boolean(*b)),
            
            ExprNode::CellRef(cell_ref) => {
                let cell = sheet.get_cell(cell_ref.row, cell_ref.col);
                match cell {
                    Some(cell) => Ok(CellValue::from_display_value(&cell.display_value)),
                    None => Ok(CellValue::Empty),
                }
            }
            
            ExprNode::Range(start, end) => {
                // Parallel processing for large ranges
                let range_size = (end.row - start.row + 1) * (end.col - start.col + 1);
                
                if range_size > 1000 {
                    // Use parallel processing for large ranges
                    self.compute_range_parallel(start, end, sheet).await
                } else {
                    // Sequential processing for small ranges
                    self.compute_range_sequential(start, end, sheet)
                }
            }
            
            ExprNode::FunctionCall { name, args } => {
                // Evaluate arguments in parallel if independent
                let arg_values = if args.len() > 1 && self.are_args_independent(args) {
                    self.evaluate_args_parallel(args, sheet).await?
                } else {
                    self.evaluate_args_sequential(args, sheet).await?
                };
                
                // Call function with optimized context
                self.functions.call_function(name, &arg_values, sheet)
            }
            
            ExprNode::BinaryOp { op, left, right } => {
                // Evaluate operands in parallel if independent
                let (left_val, right_val) = if self.are_expressions_independent(left, right) {
                    let left_future = self.compute_expression(left, sheet);
                    let right_future = self.compute_expression(right, sheet);
                    tokio::try_join!(left_future, right_future)?
                } else {
                    let left_val = self.compute_expression(left, sheet).await?;
                    let right_val = self.compute_expression(right, sheet).await?;
                    (left_val, right_val)
                };
                
                self.apply_binary_operator(op, &left_val, &right_val)
            }
            
            ExprNode::UnaryOp { op, operand } => {
                let operand_val = self.compute_expression(operand, sheet).await?;
                self.apply_unary_operator(op, &operand_val)
            }
            
            ExprNode::Error(error) => Err(error.clone()),
            
            _ => Err(FormulaError::UnsupportedOperation("Expression type not implemented".to_string())),
        }
    }

    /// Compute range values in parallel
    async fn compute_range_parallel(&self, start: &CellReference, end: &CellReference, sheet: &Sheet) -> Result<CellValue, FormulaError> {
        let cells: Vec<_> = (start.row..=end.row)
            .flat_map(|row| {
                (start.col..=end.col).map(move |col| (row, col))
            })
            .collect();

        // Process cells in parallel batches
        let batch_size = 100;
        let mut all_values = Vec::new();

        for batch in cells.chunks(batch_size) {
            let batch_values: Vec<CellValue> = batch
                .par_iter()
                .map(|(row, col)| {
                    match sheet.get_cell(*row, *col) {
                        Some(cell) => CellValue::from_display_value(&cell.display_value),
                        None => CellValue::Empty,
                    }
                })
                .collect();
            
            all_values.extend(batch_values);
        }

        Ok(CellValue::Array(all_values))
    }

    /// Compute range values sequentially (for small ranges)
    fn compute_range_sequential(&self, start: &CellReference, end: &CellReference, sheet: &Sheet) -> Result<CellValue, FormulaError> {
        let mut values = Vec::new();
        
        for row in start.row..=end.row {
            for col in start.col..=end.col {
                let value = match sheet.get_cell(row, col) {
                    Some(cell) => CellValue::from_display_value(&cell.display_value),
                    None => CellValue::Empty,
                };
                values.push(value);
            }
        }
        
        Ok(CellValue::Array(values))
    }

    /// Check if function arguments are independent (can be evaluated in parallel)
    fn are_args_independent(&self, _args: &[ExprNode]) -> bool {
        // TODO: Implement dependency analysis
        // For now, assume independence
        true
    }

    /// Check if two expressions are independent
    fn are_expressions_independent(&self, _left: &ExprNode, _right: &ExprNode) -> bool {
        // TODO: Implement dependency analysis
        // For now, assume independence
        true
    }

    /// Evaluate function arguments in parallel
    async fn evaluate_args_parallel(&mut self, args: &[ExprNode], sheet: &Sheet) -> Result<Vec<CellValue>, FormulaError> {
        let futures: Vec<_> = args.iter()
            .map(|arg| self.compute_expression(arg, sheet))
            .collect();
        
        let results = futures::future::try_join_all(futures).await?;
        Ok(results)
    }

    /// Evaluate function arguments sequentially
    async fn evaluate_args_sequential(&mut self, args: &[ExprNode], sheet: &Sheet) -> Result<Vec<CellValue>, FormulaError> {
        let mut results = Vec::new();
        for arg in args {
            let value = self.compute_expression(arg, sheet).await?;
            results.push(value);
        }
        Ok(results)
    }

    /// Apply binary operator
    fn apply_binary_operator(&self, op: &Operator, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match op {
            Operator::Add => left.add(right),
            Operator::Subtract => left.subtract(right),
            Operator::Multiply => left.multiply(right),
            Operator::Divide => left.divide(right),
            Operator::Power => left.power(right),
            Operator::Equal => Ok(CellValue::Boolean(left.equals(right))),
            Operator::NotEqual => Ok(CellValue::Boolean(!left.equals(right))),
            Operator::LessThan => Ok(CellValue::Boolean(left.less_than(right)?)),
            Operator::LessThanOrEqual => Ok(CellValue::Boolean(left.less_than_or_equal(right)?)),
            Operator::GreaterThan => Ok(CellValue::Boolean(left.greater_than(right)?)),
            Operator::GreaterThanOrEqual => Ok(CellValue::Boolean(left.greater_than_or_equal(right)?)),
            _ => Err(FormulaError::UnsupportedOperation(format!("Binary operator {:?}", op))),
        }
    }

    /// Apply unary operator
    fn apply_unary_operator(&self, op: &Operator, operand: &CellValue) -> Result<CellValue, FormulaError> {
        match op {
            Operator::UnaryMinus => operand.negate(),
            Operator::UnaryPlus => Ok(operand.clone()),
            _ => Err(FormulaError::UnsupportedOperation(format!("Unary operator {:?}", op))),
        }
    }

    /// Update cache statistics
    async fn update_cache_stats(&self, cache_hit: bool, computation_time: Duration) {
        let mut stats = self.cache_stats.lock().unwrap();
        stats.total_computations += 1;
        
        if cache_hit {
            stats.l1_hits += 1; // Simplified for this example
        }
        
        // Update average computation time
        let total_time = stats.avg_computation_time * (stats.total_computations - 1) as u32 + computation_time;
        stats.avg_computation_time = total_time / stats.total_computations as u32;
    }

    /// Get cache statistics
    pub fn get_cache_statistics(&self) -> CacheStatistics {
        self.cache_stats.lock().unwrap().clone()
    }

    /// Clear all caches
    pub fn clear_caches(&self) {
        self.l1_cache.write().unwrap().clear();
        self.l2_cache.write().unwrap().clear();
        self.l3_cache.write().unwrap().clear();
        
        let mut stats = self.cache_stats.lock().unwrap();
        stats.invalidations += 1;
    }

    /// Invalidate specific cell and its dependents
    pub fn invalidate_cell(&self, cell_key: &str) {
        // Remove from all cache levels
        self.l1_cache.write().unwrap().remove(cell_key);
        self.l2_cache.write().unwrap().remove(cell_key);
        self.l3_cache.write().unwrap().remove(cell_key);
        
        // Mark as dirty
        let mut status = self.calculation_status.write().unwrap();
        status.insert(cell_key.to_string(), CalculationStatus::Dirty);
        
        // TODO: Invalidate dependent cells using dependency graph
    }
}
