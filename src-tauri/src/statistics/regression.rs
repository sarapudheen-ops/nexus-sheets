use super::RegressionResult;

/// Perform linear regression
pub fn linear_regression(x: &[f64], y: &[f64]) -> Result<RegressionResult, String> {
    if x.len() != y.len() {
        return Err("Arrays must have same length".to_string());
    }
    if x.is_empty() {
        return Err("Arrays cannot be empty".to_string());
    }

    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;

    // Calculate slope and intercept
    let mut numerator = 0.0;
    let mut denominator = 0.0;

    for i in 0..x.len() {
        let dx = x[i] - mean_x;
        let dy = y[i] - mean_y;
        numerator += dx * dy;
        denominator += dx * dx;
    }

    if denominator == 0.0 {
        return Err("Cannot perform regression - x values have no variance".to_string());
    }

    let slope = numerator / denominator;
    let intercept = mean_y - slope * mean_x;

    // Calculate R-squared
    let mut ss_tot = 0.0;
    let mut ss_res = 0.0;

    for i in 0..x.len() {
        let predicted = slope * x[i] + intercept;
        ss_tot += (y[i] - mean_y).powi(2);
        ss_res += (y[i] - predicted).powi(2);
    }

    let r_squared = if ss_tot == 0.0 {
        0.0
    } else {
        1.0 - (ss_res / ss_tot)
    };

    // Calculate standard error
    let std_error = if x.len() > 2 {
        (ss_res / (n - 2.0)).sqrt()
    } else {
        0.0
    };

    // Generate predictions
    let predictions: Vec<f64> = x.iter().map(|&xi| slope * xi + intercept).collect();

    Ok(RegressionResult {
        slope,
        intercept,
        r_squared,
        std_error,
        predictions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_regression() {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];

        let result = linear_regression(&x, &y).unwrap();

        assert!((result.slope - 2.0).abs() < 0.001);
        assert!(result.intercept.abs() < 0.001);
        assert!((result.r_squared - 1.0).abs() < 0.001); // Perfect fit
    }

    #[test]
    fn test_regression_with_noise() {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.1, 3.9, 6.2, 7.8, 10.1];

        let result = linear_regression(&x, &y).unwrap();

        assert!(result.slope > 1.9 && result.slope < 2.1);
        assert!(result.r_squared > 0.95); // Very good fit
    }
}
