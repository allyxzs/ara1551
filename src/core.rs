//! ARA 1551 Campaign Finance Notebook — pure core.
//! Educational transparency ledger over data you supply. Not legal advice
//! and not an official filing: campaign-finance rules, caps and reporting
//! duties vary by jurisdiction — verify with the electoral authority.
use crate::json::{esc, Value};
use std::collections::BTreeMap;

pub fn demo_json() -> &'static str {
    r#"{"campaign":"Ana for Council 2026","entries":[
 {"kind":"donation","name":"Joao P.","amount":5000,"category":"individual","identified":true,"date":"2026-09-02"},
 {"kind":"donation","name":"Maria L.","amount":2500,"category":"individual","identified":true,"date":"2026-09-10"},
 {"kind":"donation","name":"Anonymous","amount":800,"category":"individual","identified":false,"date":"2026-09-12"},
 {"kind":"donation","name":"Local Bakery Ltd","amount":10000,"category":"company","identified":true,"date":"2026-09-15"},
 {"kind":"expense","name":"Print shop","amount":4200,"category":"printing","identified":true,"date":"2026-09-20"},
 {"kind":"expense","name":"Social ads","amount":3100,"category":"ads","identified":true,"date":"2026-09-25"},
 {"kind":"expense","name":"Venue rental","amount":1800,"category":"events","identified":true,"date":"2026-10-01"}]}"#
}

#[derive(Debug, Clone)]
pub struct Report {
    pub campaign: String, pub entries: usize, pub donations: f64, pub expenses: f64,
    pub balance: f64, pub unidentified_total: f64, pub unidentified_count: usize,
    pub largest_donor: String, pub largest_donation: f64,
    pub expense_by_category: BTreeMap<String, f64>, pub transparency_score: i64,
}

pub fn analyze(p: &Value) -> Result<Report, String> {
    let entries = p.get("entries").map(|v| v.as_arr()).unwrap_or(&[]);
    if entries.is_empty() { return Err("entries must not be empty".into()); }
    let mut r = Report { campaign: p.get("campaign").map(|v| v.as_str().to_string()).unwrap_or_default(),
        entries: entries.len(), donations: 0.0, expenses: 0.0, balance: 0.0,
        unidentified_total: 0.0, unidentified_count: 0, largest_donor: String::new(),
        largest_donation: 0.0, expense_by_category: BTreeMap::new(), transparency_score: 100 };
    let mut identified_amount = 0.0;
    for e in entries {
        let kind = e.get("kind").map(|v| v.as_str()).unwrap_or("");
        let amount = e.get("amount").map(|v| v.as_f64()).unwrap_or(0.0);
        if amount < 0.0 { return Err("amounts must be >= 0".into()); }
        let identified = e.get("identified").map(|v| v.as_bool()).unwrap_or(false);
        match kind {
            "donation" => { r.donations += amount;
                if amount > r.largest_donation { r.largest_donation = amount;
                    r.largest_donor = e.get("name").map(|v| v.as_str().to_string()).unwrap_or_default(); }
                if identified { identified_amount += amount; }
                else { r.unidentified_total += amount; r.unidentified_count += 1; } }
            "expense" => { r.expenses += amount;
                let cat = e.get("category").map(|v| v.as_str().to_string()).unwrap_or_else(|| "other".into());
                *r.expense_by_category.entry(cat).or_insert(0.0) += amount; }
            _ => return Err(format!("unknown kind: {}", kind)),
        }
    }
    r.balance = r.donations - r.expenses;
    if r.donations > 0.0 {
        r.transparency_score = (100.0 * identified_amount / r.donations).round() as i64;
    }
    Ok(r)
}

pub fn report_json(r: &Report) -> String {
    let cats: Vec<String> = r.expense_by_category.iter()
        .map(|(k, v)| format!("{}:{:.2}", esc(k), v)).collect();
    format!("{{\"agent\":\"ara1551\",\"campaign\":{},\"entries\":{},\"donations_total\":{:.2},\"expenses_total\":{:.2},\"balance\":{:.2},\"unidentified_total\":{:.2},\"unidentified_count\":{},\"largest_donor\":{},\"largest_donation\":{:.2},\"expense_by_category\":{{{}}},\"transparency_score\":{},\"disclaimer\":\"Educational ledger over supplied data; not legal advice or an official filing. Verify caps and reporting duties with the electoral authority.\"}}",
        esc(&r.campaign), r.entries, r.donations, r.expenses, r.balance,
        r.unidentified_total, r.unidentified_count, esc(&r.largest_donor),
        r.largest_donation, cats.join(","), r.transparency_score)
}

pub fn chart_svg() -> String {
    let p = crate::json::parse(demo_json()).unwrap();
    let r = analyze(&p).unwrap();
    let rows = [("donations", r.donations), ("expenses", r.expenses), ("balance", r.balance)];
    let max = r.donations.max(1.0);
    let mut bars = String::new();
    for (i, (label, v)) in rows.iter().enumerate() {
        let y = 80 + i * 70;
        let w = (500.0 * v / max) as i64;
        bars.push_str(&format!("<text x=\"30\" y=\"{}\" fill=\"#e2e8f0\" font-size=\"15\">{}</text><rect x=\"190\" y=\"{}\" width=\"500\" height=\"26\" rx=\"8\" fill=\"#1e293b\"/><rect x=\"190\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"8\" fill=\"#a3e635\"/><text x=\"705\" y=\"{}\" fill=\"#a3e635\" font-size=\"15\">{:.0}</text>",
            y + 18, label, y, y, w, y + 18, v));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 340\"><rect width=\"800\" height=\"340\" fill=\"#0b1020\"/><text x=\"30\" y=\"42\" fill=\"#eef2ff\" font-size=\"22\" font-family=\"sans-serif\">ARA 1551 · Campaign ledger</text>{}<text x=\"30\" y=\"318\" fill=\"#94a3b8\" font-size=\"14\">transparency {}/100 · demo 2026-12-18</text></svg>\n", bars, r.transparency_score)
}
