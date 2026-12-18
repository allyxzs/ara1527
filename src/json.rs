//! Minimal JSON field extraction (std only, flat objects).
pub fn get_f64(s: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn get_bool(s: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    match s.find(&pat) { Some(i) => s[i + pat.len()..].trim_start().strip_prefix(':').map(|r| r.trim_start().starts_with("true")).unwrap_or(false), None => false }
}
pub fn get_str(s: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let mut out = String::new(); let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c { '"' => return Some(out), '\\' => { if let Some(n) = chars.next() { out.push(n); } } _ => out.push(c) }
    }
    None
}
pub fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
