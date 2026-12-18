//! Minimal JSON parser/escaper (stdlib only).
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(BTreeMap<String, Value>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> { if let Value::Obj(m) = self { m.get(k) } else { None } }
    pub fn as_str(&self) -> &str { if let Value::Str(s) = self { s } else { "" } }
    pub fn as_f64(&self) -> f64 { if let Value::Num(n) = self { *n } else { 0.0 } }
    pub fn as_bool(&self) -> bool { matches!(self, Value::Bool(true)) }
    pub fn as_arr(&self) -> &[Value] { if let Value::Arr(v) = self { v } else { &[] } }
}
pub fn parse(s: &str) -> Result<Value, String> {
    let b: Vec<char> = s.chars().collect(); let mut i = 0usize;
    let v = value(&b, &mut i)?; ws(&b, &mut i);
    if i != b.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn ws(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn value(b: &[char], i: &mut usize) -> Result<Value, String> {
    ws(b, i); if *i >= b.len() { return Err("unexpected end".into()); }
    match b[*i] {
        '{' => { *i += 1; let mut m = BTreeMap::new(); ws(b, i);
            if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Value::Obj(m)); }
            loop { let k = match value(b, i)? { Value::Str(s) => s, _ => return Err("key must be string".into()) };
                ws(b, i); if *i >= b.len() || b[*i] != ':' { return Err("expected :".into()); } *i += 1;
                let v = value(b, i)?; m.insert(k, v); ws(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == '}' { *i += 1; break; }
                return Err("expected , or }".into()); }
            Ok(Value::Obj(m)) }
        '[' => { *i += 1; let mut v = Vec::new(); ws(b, i);
            if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Value::Arr(v)); }
            loop { v.push(value(b, i)?); ws(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == ']' { *i += 1; break; }
                return Err("expected , or ]".into()); }
            Ok(Value::Arr(v)) }
        '"' => Ok(Value::Str(string(b, i)?)),
        't' => lit(b, i, "true", Value::Bool(true)),
        'f' => lit(b, i, "false", Value::Bool(false)),
        'n' => lit(b, i, "null", Value::Null),
        _ => { let start = *i;
            while *i < b.len() && "-+0123456789.eE".contains(b[*i]) { *i += 1; }
            let s: String = b[start..*i].iter().collect();
            s.parse::<f64>().map(Value::Num).map_err(|_| "bad number".to_string()) }
    }
}
fn lit(b: &[char], i: &mut usize, word: &str, v: Value) -> Result<Value, String> {
    for c in word.chars() { if *i >= b.len() || b[*i] != c { return Err("bad literal".into()); } *i += 1; }
    Ok(v)
}
fn string(b: &[char], i: &mut usize) -> Result<String, String> {
    *i += 1; let mut out = String::new();
    while *i < b.len() {
        match b[*i] { '"' => { *i += 1; return Ok(out); }
            '\\' => { *i += 1; if *i >= b.len() { break; }
                match b[*i] { 'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'),
                    'u' => { let hex: String = b[*i+1..(*i+5).min(b.len())].iter().collect();
                        if let Ok(n) = u32::from_str_radix(&hex, 16) { if let Some(c) = char::from_u32(n) { out.push(c); } }
                        *i += 4; }
                    c => out.push(c) } *i += 1; }
            c => { out.push(c); *i += 1; } }
    }
    Err("unterminated string".into())
}
pub fn esc(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"),
        '\n' => o.push_str("\\n"), c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
        c => o.push(c) } }
    o.push('"'); o
}
