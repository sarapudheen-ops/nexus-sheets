/// Advanced statistical distribution functions
use std::f64::consts::{E, PI};

/// NORM.DIST - Normal distribution
pub fn norm_dist(x: f64, mean: f64, std_dev: f64, cumulative: bool) -> Result<f64, String> {
    if std_dev <= 0.0 {
        return Err("Standard deviation must be positive".to_string());
    }
    
    if cumulative {
        // Cumulative distribution function (CDF)
        Ok(0.5 * (1.0 + erf((x - mean) / (std_dev * 2.0_f64.sqrt()))))
    } else {
        // Probability density function (PDF)
        let coefficient = 1.0 / (std_dev * (2.0 * PI).sqrt());
        let exponent = -((x - mean).powi(2)) / (2.0 * std_dev.powi(2));
        Ok(coefficient * E.powf(exponent))
    }
}

/// NORM.S.DIST - Standard normal distribution (mean=0, std_dev=1)
pub fn norm_s_dist(z: f64, cumulative: bool) -> Result<f64, String> {
    norm_dist(z, 0.0, 1.0, cumulative)
}

/// NORM.INV - Inverse of normal cumulative distribution
pub fn norm_inv(probability: f64, mean: f64, std_dev: f64) -> Result<f64, String> {
    if probability <= 0.0 || probability >= 1.0 {
        return Err("Probability must be between 0 and 1".to_string());
    }
    if std_dev <= 0.0 {
        return Err("Standard deviation must be positive".to_string());
    }
    
    // Use inverse standard normal and transform
    let z = norm_s_inv(probability)?;
    Ok(mean + z * std_dev)
}

/// NORM.S.INV - Inverse of standard normal cumulative distribution
pub fn norm_s_inv(probability: f64) -> Result<f64, String> {
    if probability <= 0.0 || probability >= 1.0 {
        return Err("Probability must be between 0 and 1".to_string());
    }
    
    // Rational approximation (Beasley-Springer-Moro algorithm)
    Ok(inverse_normal_cdf(probability))
}

/// T.DIST - Student's t-distribution
pub fn t_dist(x: f64, degrees_freedom: f64, cumulative: bool) -> Result<f64, String> {
    if degrees_freedom < 1.0 {
        return Err("Degrees of freedom must be at least 1".to_string());
    }
    
    if cumulative {
        // Simplified CDF approximation
        Ok(student_t_cdf(x, degrees_freedom))
    } else {
        // PDF
        let df = degrees_freedom;
        let coefficient = gamma((df + 1.0) / 2.0) / (((df * PI).sqrt()) * gamma(df / 2.0));
        let value = coefficient * (1.0 + x.powi(2) / df).powf(-(df + 1.0) / 2.0);
        Ok(value)
    }
}

/// T.DIST.2T - Two-tailed Student's t-distribution
pub fn t_dist_2t(x: f64, degrees_freedom: f64) -> Result<f64, String> {
    if x < 0.0 {
        return Err("X must be non-negative for 2-tailed test".to_string());
    }
    
    let one_tail = 1.0 - t_dist(x, degrees_freedom, true)?;
    Ok(2.0 * one_tail)
}

/// T.DIST.RT - Right-tailed Student's t-distribution
pub fn t_dist_rt(x: f64, degrees_freedom: f64) -> Result<f64, String> {
    Ok(1.0 - t_dist(x, degrees_freedom, true)?)
}

/// T.INV - Inverse of Student's t-distribution
pub fn t_inv(probability: f64, degrees_freedom: f64) -> Result<f64, String> {
    if probability <= 0.0 || probability >= 1.0 {
        return Err("Probability must be between 0 and 1".to_string());
    }
    if degrees_freedom < 1.0 {
        return Err("Degrees of freedom must be at least 1".to_string());
    }
    
    // Simplified inverse using Newton's method
    Ok(inverse_t_distribution(probability, degrees_freedom))
}

/// CHISQ.DIST - Chi-squared distribution
pub fn chisq_dist(x: f64, degrees_freedom: f64, cumulative: bool) -> Result<f64, String> {
    if x < 0.0 {
        return Err("X must be non-negative".to_string());
    }
    if degrees_freedom < 1.0 {
        return Err("Degrees of freedom must be at least 1".to_string());
    }
    
    let k = degrees_freedom;
    if cumulative {
        // Simplified CDF
        Ok(lower_incomplete_gamma(k / 2.0, x / 2.0) / gamma(k / 2.0))
    } else {
        // PDF
        let coefficient = 1.0 / (2.0_f64.powf(k / 2.0) * gamma(k / 2.0));
        let value = coefficient * x.powf(k / 2.0 - 1.0) * E.powf(-x / 2.0);
        Ok(value)
    }
}

/// CHISQ.DIST.RT - Right-tailed Chi-squared distribution
pub fn chisq_dist_rt(x: f64, degrees_freedom: f64) -> Result<f64, String> {
    Ok(1.0 - chisq_dist(x, degrees_freedom, true)?)
}

/// F.DIST - F-distribution
pub fn f_dist(x: f64, df1: f64, df2: f64, cumulative: bool) -> Result<f64, String> {
    if x < 0.0 {
        return Err("X must be non-negative".to_string());
    }
    if df1 < 1.0 || df2 < 1.0 {
        return Err("Degrees of freedom must be at least 1".to_string());
    }
    
    if cumulative {
        // Simplified CDF using beta function relationship
        let numerator = (df1 * x) / (df1 * x + df2);
        Ok(incomplete_beta(df1 / 2.0, df2 / 2.0, numerator))
    } else {
        // PDF
        let d1 = df1;
        let d2 = df2;
        let numerator = (d1 / d2).powf(d1 / 2.0) * x.powf(d1 / 2.0 - 1.0);
        let denominator = beta_function(d1 / 2.0, d2 / 2.0) * (1.0 + (d1 * x) / d2).powf((d1 + d2) / 2.0);
        Ok(numerator / denominator)
    }
}

/// F.DIST.RT - Right-tailed F-distribution
pub fn f_dist_rt(x: f64, df1: f64, df2: f64) -> Result<f64, String> {
    Ok(1.0 - f_dist(x, df1, df2, true)?)
}

/// EXPON.DIST - Exponential distribution
pub fn expon_dist(x: f64, lambda: f64, cumulative: bool) -> Result<f64, String> {
    if x < 0.0 {
        return Err("X must be non-negative".to_string());
    }
    if lambda <= 0.0 {
        return Err("Lambda must be positive".to_string());
    }
    
    if cumulative {
        Ok(1.0 - E.powf(-lambda * x))
    } else {
        Ok(lambda * E.powf(-lambda * x))
    }
}

/// POISSON.DIST - Poisson distribution
pub fn poisson_dist(x: f64, mean: f64, cumulative: bool) -> Result<f64, String> {
    if x < 0.0 {
        return Err("X must be non-negative".to_string());
    }
    if mean <= 0.0 {
        return Err("Mean must be positive".to_string());
    }
    
    let k = x.floor();
    if cumulative {
        let mut sum = 0.0;
        for i in 0..=k as i32 {
            sum += (mean.powi(i) * E.powf(-mean)) / factorial(i as f64);
        }
        Ok(sum)
    } else {
        Ok((mean.powf(k) * E.powf(-mean)) / factorial(k))
    }
}

// Helper functions

fn erf(x: f64) -> f64 {
    // Error function approximation (Abramowitz and Stegun)
    let a1 = 0.254829592;
    let a2 = -0.284496736;
    let a3 = 1.421413741;
    let a4 = -1.453152027;
    let a5 = 1.061405429;
    let p = 0.3275911;

    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();

    let t = 1.0 / (1.0 + p * x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * E.powf(-x * x);

    sign * y
}

fn inverse_normal_cdf(p: f64) -> f64 {
    // Rational approximation for inverse normal CDF
    let c = [2.515517, 0.802853, 0.010328];
    let d = [1.432788, 0.189269, 0.001308];
    
    let q = if p < 0.5 { p } else { 1.0 - p };
    let t = (-2.0 * q.ln()).sqrt();
    
    let numerator = c[0] + c[1] * t + c[2] * t * t;
    let denominator = 1.0 + d[0] * t + d[1] * t * t + d[2] * t * t * t;
    let result = t - numerator / denominator;
    
    if p < 0.5 { -result } else { result }
}

fn student_t_cdf(x: f64, df: f64) -> f64 {
    // Simplified approximation
    let a = 0.5 + 0.5 * x / (df + x * x).sqrt();
    a.min(1.0).max(0.0)
}

fn inverse_t_distribution(p: f64, df: f64) -> f64 {
    // Newton's method approximation
    let mut x = inverse_normal_cdf(p);
    for _ in 0..10 {
        let fx = student_t_cdf(x, df) - p;
        if fx.abs() < 1e-10 { break; }
        let dfx = t_dist(x, df, false).unwrap_or(1e-10);
        x -= fx / dfx;
    }
    x
}

fn gamma(x: f64) -> f64 {
    // Stirling's approximation for gamma function
    if x < 0.5 {
        PI / ((PI * x).sin() * gamma(1.0 - x))
    } else {
        let x = x - 1.0;
        ((2.0 * PI) / x).sqrt() * (x / E).powf(x)
    }
}

fn lower_incomplete_gamma(s: f64, x: f64) -> f64 {
    // Series expansion approximation
    let mut sum = 0.0;
    let mut term = 1.0 / s;
    sum += term;
    
    for n in 1..100 {
        term *= x / (s + n as f64);
        sum += term;
        if term.abs() < 1e-10 { break; }
    }
    
    sum * x.powf(s) * E.powf(-x)
}

fn beta_function(a: f64, b: f64) -> f64 {
    gamma(a) * gamma(b) / gamma(a + b)
}

fn incomplete_beta(a: f64, b: f64, x: f64) -> f64 {
    // Simplified incomplete beta function
    if x <= 0.0 { return 0.0; }
    if x >= 1.0 { return 1.0; }
    
    // Series approximation
    let mut sum = 0.0;
    let mut term = x.powf(a) * (1.0 - x).powf(b) / (a * beta_function(a, b));
    
    for n in 0..50 {
        sum += term;
        term *= x * (b - n as f64 - 1.0) / ((a + n as f64 + 1.0) * (n as f64 + 1.0));
        if term.abs() < 1e-10 { break; }
    }
    
    sum
}

fn factorial(n: f64) -> f64 {
    if n <= 1.0 { return 1.0; }
    gamma(n + 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_norm_dist() {
        // Standard normal at mean
        let result = norm_dist(0.0, 0.0, 1.0, false).unwrap();
        assert!((result - 0.3989).abs() < 0.001); // 1/sqrt(2π) ≈ 0.3989
    }

    #[test]
    fn test_norm_s_dist() {
        let result = norm_s_dist(0.0, true).unwrap();
        assert!((result - 0.5).abs() < 0.001); // CDF at 0 should be 0.5
    }

    #[test]
    fn test_expon_dist() {
        let result = expon_dist(1.0, 1.0, false).unwrap();
        assert!((result - (1.0 / E)).abs() < 0.001);
    }

    #[test]
    fn test_poisson_dist() {
        let result = poisson_dist(2.0, 3.0, false).unwrap();
        assert!(result > 0.0 && result < 1.0);
    }
}
