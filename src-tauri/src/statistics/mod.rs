pub mod descriptive;
pub mod regression;
pub mod hypothesis;
pub mod forecasting;
pub mod distributions;

use serde::{Deserialize, Serialize};

/// Statistical analysis engine
pub struct StatisticsEngine;

impl StatisticsEngine {
    pub fn new() -> Self {
        StatisticsEngine
    }

    /// Calculate descriptive statistics
    pub fn descriptive_stats(&self, data: &[f64]) -> DescriptiveStats {
        descriptive::calculate_descriptive_stats(data)
    }

    /// Perform linear regression
    pub fn linear_regression(&self, x: &[f64], y: &[f64]) -> Result<RegressionResult, String> {
        regression::linear_regression(x, y)
    }

    /// Perform t-test
    pub fn t_test(&self, sample1: &[f64], sample2: &[f64], paired: bool) -> Result<TTestResult, String> {
        hypothesis::t_test(sample1, sample2, paired)
    }

    /// Calculate correlation
    pub fn correlation(&self, x: &[f64], y: &[f64]) -> Result<f64, String> {
        if x.len() != y.len() {
            return Err("Arrays must have same length".to_string());
        }
        if x.is_empty() {
            return Err("Arrays cannot be empty".to_string());
        }

        let mean_x = x.iter().sum::<f64>() / x.len() as f64;
        let mean_y = y.iter().sum::<f64>() / y.len() as f64;

        let mut numerator = 0.0;
        let mut sum_sq_x = 0.0;
        let mut sum_sq_y = 0.0;

        for i in 0..x.len() {
            let dx = x[i] - mean_x;
            let dy = y[i] - mean_y;
            numerator += dx * dy;
            sum_sq_x += dx * dx;
            sum_sq_y += dy * dy;
        }

        let denominator = (sum_sq_x * sum_sq_y).sqrt();
        if denominator == 0.0 {
            return Err("Cannot calculate correlation - standard deviation is zero".to_string());
        }

        Ok(numerator / denominator)
    }

    /// Calculate covariance
    pub fn covariance(&self, x: &[f64], y: &[f64]) -> Result<f64, String> {
        if x.len() != y.len() {
            return Err("Arrays must have same length".to_string());
        }
        if x.is_empty() {
            return Err("Arrays cannot be empty".to_string());
        }

        let mean_x = x.iter().sum::<f64>() / x.len() as f64;
        let mean_y = y.iter().sum::<f64>() / y.len() as f64;

        let sum: f64 = x.iter()
            .zip(y.iter())
            .map(|(&xi, &yi)| (xi - mean_x) * (yi - mean_y))
            .sum();

        Ok(sum / (x.len() - 1) as f64)
    }

    /// Normal distribution (PDF/CDF)
    pub fn norm_dist(&self, x: f64, mean: f64, std_dev: f64, cumulative: bool) -> Result<f64, String> {
        distributions::norm_dist(x, mean, std_dev, cumulative)
    }

    /// Standard normal distribution (PDF/CDF)
    pub fn norm_s_dist(&self, z: f64, cumulative: bool) -> Result<f64, String> {
        distributions::norm_s_dist(z, cumulative)
    }

    /// Inverse of normal cumulative distribution
    pub fn norm_inv(&self, probability: f64, mean: f64, std_dev: f64) -> Result<f64, String> {
        distributions::norm_inv(probability, mean, std_dev)
    }

    /// Inverse of standard normal cumulative distribution
    pub fn norm_s_inv(&self, probability: f64) -> Result<f64, String> {
        distributions::norm_s_inv(probability)
    }

    /// Student's t-distribution (PDF/CDF)
    pub fn t_dist(&self, x: f64, degrees_freedom: f64, cumulative: bool) -> Result<f64, String> {
        distributions::t_dist(x, degrees_freedom, cumulative)
    }

    /// Two-tailed Student's t-distribution
    pub fn t_dist_2t(&self, x: f64, degrees_freedom: f64) -> Result<f64, String> {
        distributions::t_dist_2t(x, degrees_freedom)
    }

    /// Right-tailed Student's t-distribution
    pub fn t_dist_rt(&self, x: f64, degrees_freedom: f64) -> Result<f64, String> {
        distributions::t_dist_rt(x, degrees_freedom)
    }

    /// Inverse of Student's t-distribution
    pub fn t_inv(&self, probability: f64, degrees_freedom: f64) -> Result<f64, String> {
        distributions::t_inv(probability, degrees_freedom)
    }

    /// Chi-squared distribution (PDF/CDF)
    pub fn chisq_dist(&self, x: f64, degrees_freedom: f64, cumulative: bool) -> Result<f64, String> {
        distributions::chisq_dist(x, degrees_freedom, cumulative)
    }

    /// Right-tailed Chi-squared distribution
    pub fn chisq_dist_rt(&self, x: f64, degrees_freedom: f64) -> Result<f64, String> {
        distributions::chisq_dist_rt(x, degrees_freedom)
    }

    /// F-distribution (PDF/CDF)
    pub fn f_dist(&self, x: f64, df1: f64, df2: f64, cumulative: bool) -> Result<f64, String> {
        distributions::f_dist(x, df1, df2, cumulative)
    }

    /// Right-tailed F-distribution
    pub fn f_dist_rt(&self, x: f64, df1: f64, df2: f64) -> Result<f64, String> {
        distributions::f_dist_rt(x, df1, df2)
    }

    /// Exponential distribution (PDF/CDF)
    pub fn expon_dist(&self, x: f64, lambda: f64, cumulative: bool) -> Result<f64, String> {
        distributions::expon_dist(x, lambda, cumulative)
    }

    /// Poisson distribution (PMF/CDF)
    pub fn poisson_dist(&self, x: f64, mean: f64, cumulative: bool) -> Result<f64, String> {
        distributions::poisson_dist(x, mean, cumulative)
    }

    /// Simple moving average
    pub fn moving_average(&self, data: &[f64], window: usize) -> Result<Vec<f64>, String> {
        if window == 0 || window > data.len() {
            return Err("Invalid window size".to_string());
        }

        let mut result = Vec::new();
        for i in window - 1..data.len() {
            let sum: f64 = data[i - window + 1..=i].iter().sum();
            result.push(sum / window as f64);
        }

        Ok(result)
    }

    /// Exponential moving average
    pub fn exponential_moving_average(&self, data: &[f64], alpha: f64) -> Result<Vec<f64>, String> {
        if alpha <= 0.0 || alpha > 1.0 {
            return Err("Alpha must be between 0 and 1".to_string());
        }
        if data.is_empty() {
            return Err("Data cannot be empty".to_string());
        }

        let mut result = vec![data[0]];
        for i in 1..data.len() {
            let ema = alpha * data[i] + (1.0 - alpha) * result[i - 1];
            result.push(ema);
        }

        Ok(result)
    }

    /// Calculate percentile
    pub fn percentile(&self, data: &[f64], percentile: f64) -> Result<f64, String> {
        if percentile < 0.0 || percentile > 100.0 {
            return Err("Percentile must be between 0 and 100".to_string());
        }
        if data.is_empty() {
            return Err("Data cannot be empty".to_string());
        }

        let mut sorted = data.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let index = (percentile / 100.0) * (sorted.len() - 1) as f64;
        let lower = index.floor() as usize;
        let upper = index.ceil() as usize;

        if lower == upper {
            Ok(sorted[lower])
        } else {
            let fraction = index - lower as f64;
            Ok(sorted[lower] + fraction * (sorted[upper] - sorted[lower]))
        }
    }
}

impl Default for StatisticsEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Descriptive statistics result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptiveStats {
    pub count: usize,
    pub mean: f64,
    pub median: f64,
    pub mode: Option<f64>,
    pub std_dev: f64,
    pub variance: f64,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub sum: f64,
    pub skewness: f64,
    pub kurtosis: f64,
}

/// Regression result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionResult {
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
    pub std_error: f64,
    pub predictions: Vec<f64>,
}

/// T-test result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TTestResult {
    pub t_statistic: f64,
    pub p_value: f64,
    pub degrees_of_freedom: f64,
    pub mean_difference: f64,
    pub confidence_interval_95: (f64, f64),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correlation() {
        let engine = StatisticsEngine::new();
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];
        
        let corr = engine.correlation(&x, &y).unwrap();
        assert!((corr - 1.0).abs() < 0.001); // Perfect positive correlation
    }

    #[test]
    fn test_moving_average() {
        let engine = StatisticsEngine::new();
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        
        let ma = engine.moving_average(&data, 3).unwrap();
        assert_eq!(ma.len(), 3);
        assert!((ma[0] - 2.0).abs() < 0.001); // (1+2+3)/3 = 2
        assert!((ma[1] - 3.0).abs() < 0.001); // (2+3+4)/3 = 3
    }

    #[test]
    fn test_percentile() {
        let engine = StatisticsEngine::new();
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        
        let p50 = engine.percentile(&data, 50.0).unwrap();
        assert!((p50 - 3.0).abs() < 0.001); // Median
        
        let p100 = engine.percentile(&data, 100.0).unwrap();
        assert!((p100 - 5.0).abs() < 0.001); // Max
    }

    #[test]
    fn test_exponential_moving_average() {
        let engine = StatisticsEngine::new();
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        
        let ema = engine.exponential_moving_average(&data, 0.5).unwrap();
        assert_eq!(ema.len(), 5);
        assert_eq!(ema[0], 1.0); // First value same as data
    }
}
