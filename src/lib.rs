use serde::Serialize;

#[derive(Debug, Serialize, PartialEq)]
pub enum Strength {
    Weak,
    Medium,
    Strong,
}

pub fn check_strength(password: &str) -> (Strength, u8) {
    let length_ok = password.len() >= 8;
    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password.chars().any(|c| !c.is_alphanumeric());

    let mut score = 0;
    if length_ok { score += 1; }
    if has_upper { score += 1; }
    if has_lower { score += 1; }
    if has_digit { score += 1; }
    if has_special { score += 1; }

    let strength = match score {
        5 => Strength::Strong,
        3 | 4 => Strength::Medium,
        _ => Strength::Weak,
    };
    
    (strength, score)
}
