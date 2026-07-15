// Auto-generated module 700 for Travel

pub const TAG_700: &str = "travel-700";

pub fn compute700(values: &[i64]) -> i64 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

pub fn classify700(weight: i64) -> &'static str {
    if weight == 0 {
        "empty"
    } else if weight > 100 {
        "heavy"
    } else {
        "light"
    }
}
