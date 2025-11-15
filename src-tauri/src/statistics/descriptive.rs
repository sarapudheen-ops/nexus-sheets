use super::DescriptiveStats;
use std::collections::HashMap;

pub fn calculate_descriptive_stats(data: &[f64]) -> DescriptiveStats {
    if data.is_empty() {
        return DescriptiveStats {
            count: 0,
            mean: 0.0,
            median: 0.0,
            mode: None,
            std_dev: 0.0,
            variance: 0.0,
            min: 0.0,
            max: 0.0,
            range: 0.0,
            sum: 0.0,
            skewness: 0.0,
            kurtosis: 0.0,
        };
    }

    let count = data.len();
    let sum: f64 = data.iter().sum();
    let mean = sum / count as f64;

    // Calculate variance and std dev
    let variance = data.iter()
        .map(|&x| (x - mean).powi(2))
        .sum::<f64>() / count as f64;
    let std_dev = variance.sqrt();

    // Calculate median
    let mut sorted = data.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = if count % 2 == 0 {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    } else {
        sorted[count / 2]
    };

    // Calculate mode
    let mode = calculate_mode(data);

    // Min and max
    let min = sorted[0];
    let max = sorted[count - 1];
    let range = max - min;

    // Calculate skewness
    let skewness = if std_dev > 0.0 {
        data.iter()
            .map(|&x| ((x - mean) / std_dev).powi(3))
            .sum::<f64>() / count as f64
    } else {
        0.0
    };

    // Calculate kurtosis
    let kurtosis = if std_dev > 0.0 {
        data.iter()
            .map(|&x| ((x - mean) / std_dev).powi(4))
            .sum::<f64>() / count as f64 - 3.0 // Excess kurtosis
    } else {
        0.0
    };

    DescriptiveStats {
        count,
        mean,
        median,
        mode,
        std_dev,
        variance,
        min,
        max,
        range,
        sum,
        skewness,
        kurtosis,
    }
}

fn calculate_mode(data: &[f64]) -> Option<f64> {
    let mut frequency: HashMap<String, usize> = HashMap::new();
    
    // Round to 10 decimal places to handle floating point comparison
    for &value in data {
        let key = format!("{:.10}", value);
        *frequency.entry(key).or_insert(0) += 1;
    }

    let max_frequency = frequency.values().max().copied()?;
    
    // Only return mode if it appears more than once
    if max_frequency <= 1 {
        return None;
    }

    let mode_key = frequency.iter()
        .find(|(_, &count)| count == max_frequency)?
        .0;

    mode_key.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptive_stats() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let stats = calculate_descriptive_stats(&data);
        
        assert_eq!(stats.count, 5);
        assert_eq!(stats.mean, 3.0);
        assert_eq!(stats.median, 3.0);
        assert_eq!(stats.sum, 15.0);
        assert_eq!(stats.min, 1.0);
        assert_eq!(stats.max, 5.0);
        assert_eq!(stats.range, 4.0);
    }

    #[test]
    fn test_empty_data() {
        let data: Vec<f64> = vec![];
        let stats = calculate_descriptive_stats(&data);
        
        assert_eq!(stats.count, 0);
        assert_eq!(stats.mean, 0.0);
    }

    #[test]
    fn test_mode() {
        let data = vec![1.0, 2.0, 2.0, 3.0, 4.0];
        let stats = calculate_descriptive_stats(&data);
        
        assert_eq!(stats.mode, Some(2.0));
    }
}
