use super::TTestResult;

/// Perform t-test
pub fn t_test(sample1: &[f64], sample2: &[f64], paired: bool) -> Result<TTestResult, String> {
    if sample1.is_empty() || sample2.is_empty() {
        return Err("Samples cannot be empty".to_string());
    }

    if paired && sample1.len() != sample2.len() {
        return Err("Paired t-test requires equal sample sizes".to_string());
    }

    if paired {
        paired_t_test(sample1, sample2)
    } else {
        independent_t_test(sample1, sample2)
    }
}

fn paired_t_test(sample1: &[f64], sample2: &[f64]) -> Result<TTestResult, String> {
    let n = sample1.len() as f64;
    
    // Calculate differences
    let differences: Vec<f64> = sample1.iter()
        .zip(sample2.iter())
        .map(|(a, b)| a - b)
        .collect();

    let mean_diff: f64 = differences.iter().sum::<f64>() / n;
    let variance: f64 = differences.iter()
        .map(|d| (d - mean_diff).powi(2))
        .sum::<f64>() / (n - 1.0);
    
    let std_error = (variance / n).sqrt();
    let t_statistic = mean_diff / std_error;
    let df = n - 1.0;

    // Simplified p-value calculation (would use proper t-distribution in production)
    let p_value = estimate_p_value(t_statistic.abs(), df);

    // Confidence interval
    let t_critical = 1.96; // Approximate for 95% CI
    let margin = t_critical * std_error;

    Ok(TTestResult {
        t_statistic,
        p_value,
        degrees_of_freedom: df,
        mean_difference: mean_diff,
        confidence_interval_95: (mean_diff - margin, mean_diff + margin),
    })
}

fn independent_t_test(sample1: &[f64], sample2: &[f64]) -> Result<TTestResult, String> {
    let n1 = sample1.len() as f64;
    let n2 = sample2.len() as f64;

    let mean1: f64 = sample1.iter().sum::<f64>() / n1;
    let mean2: f64 = sample2.iter().sum::<f64>() / n2;
    let mean_diff = mean1 - mean2;

    let var1: f64 = sample1.iter()
        .map(|x| (x - mean1).powi(2))
        .sum::<f64>() / (n1 - 1.0);
    
    let var2: f64 = sample2.iter()
        .map(|x| (x - mean2).powi(2))
        .sum::<f64>() / (n2 - 1.0);

    // Pooled variance
    let pooled_var = ((n1 - 1.0) * var1 + (n2 - 1.0) * var2) / (n1 + n2 - 2.0);
    let std_error = (pooled_var * (1.0 / n1 + 1.0 / n2)).sqrt();
    
    let t_statistic = mean_diff / std_error;
    let df = n1 + n2 - 2.0;

    let p_value = estimate_p_value(t_statistic.abs(), df);

    let t_critical = 1.96;
    let margin = t_critical * std_error;

    Ok(TTestResult {
        t_statistic,
        p_value,
        degrees_of_freedom: df,
        mean_difference: mean_diff,
        confidence_interval_95: (mean_diff - margin, mean_diff + margin),
    })
}

fn estimate_p_value(t_abs: f64, df: f64) -> f64 {
    // Very simplified p-value estimation
    // In production, use proper t-distribution CDF
    if t_abs > 2.576 {
        0.01 // p < 0.01
    } else if t_abs > 1.96 {
        0.05 // p < 0.05
    } else if t_abs > 1.645 {
        0.10 // p < 0.10
    } else {
        0.20 // p > 0.10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paired_t_test() {
        let before = vec![120.0, 125.0, 130.0, 135.0, 140.0];
        let after = vec![115.0, 120.0, 125.0, 130.0, 135.0];

        let result = t_test(&before, &after, true).unwrap();

        assert!(result.t_statistic > 0.0); // Expect positive t (before > after)
        assert!(result.mean_difference > 0.0);
    }

    #[test]
    fn test_independent_t_test() {
        let group1 = vec![10.0, 12.0, 15.0, 14.0, 13.0];
        let group2 = vec![8.0, 9.0, 11.0, 10.0, 9.0];

        let result = t_test(&group1, &group2, false).unwrap();

        assert!(result.t_statistic > 0.0); // Expect group1 > group2
        assert!(result.degrees_of_freedom > 0.0);
    }
}
