// Auto-generated module 308 for Travel

pub const TAG_308: &str = "travel-308";

pub fn compute308(values: &[i64]) -> i64 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

pub fn classify308(weight: i64) -> &'static str {
    if weight == 0 {
        "empty"
    } else if weight > 100 {
        "heavy"
    } else {
        "light"
    }
}
