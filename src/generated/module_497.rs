// Auto-generated module 497 for Travel

pub const TAG_497: &str = "travel-497";

pub fn compute497(values: &[i64]) -> i64 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

pub fn classify497(weight: i64) -> &'static str {
    if weight == 0 {
        "empty"
    } else if weight > 100 {
        "heavy"
    } else {
        "light"
    }
}
