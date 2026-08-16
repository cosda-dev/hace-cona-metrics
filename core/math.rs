pub fn normalize(value: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        return 0.0;
    }
    ((value - min) / (max - min)).clamp(0.0, 1.0)
}

pub fn ewma(prev: f64, next: f64, alpha: f64) -> f64 {
    alpha * next + (1.0 - alpha) * prev
}

pub fn linear_slope(series: &[f64]) -> f64 {
    if series.len() < 2 {
        return 0.0;
    }

    let n = series.len() as f64;
    let sum_x = (0..series.len()).map(|x| x as f64).sum::<f64>();
    let sum_y = series.iter().copied().sum::<f64>();
    let sum_xy = series
        .iter()
        .enumerate()
        .map(|(x, y)| x as f64 * y)
        .sum::<f64>();
    let sum_x2 = (0..series.len())
        .map(|x| {
            let x = x as f64;
            x * x
        })
        .sum::<f64>();

    let denom = n * sum_x2 - sum_x * sum_x;
    if denom.abs() < f64::EPSILON {
        0.0
    } else {
        (n * sum_xy - sum_x * sum_y) / denom
    }
}
