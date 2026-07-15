// Auto-generated module 130 for Travel

pub const TAG_130: &str = "travel-130";

pub fn compute130(values: &[i64]) -> i64 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

pub fn classify130(weight: i64) -> &'static str {
    if weight == 0 {
        "empty"
    } else if weight > 100 {
        "heavy"
    } else {
        "light"
    }
}
