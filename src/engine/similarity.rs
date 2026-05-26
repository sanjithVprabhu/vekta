

pub fn cosine_similarity(a:&[f64],b:&[f64]) -> f64{
    let dot:f64 = a.iter().zip(b.iter()).map(|(x,y)|x*y).sum();
    let mag_a = a.iter().map(|x|x*x).sum::<f64>().sqrt();
    let mag_b: f64 = b.iter().map(|x|x*x).sum::<f64>().sqrt();
    let denom = mag_a * mag_b;
    if denom == 0.0 {
        return 0.0;
    }
    dot / denom
}