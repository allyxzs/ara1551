use ara1551::core::{analyze, chart_svg, demo_json, report_json};
use ara1551::json::parse;
use ara1551::web::PAGE;

#[test]
fn demo_ledger() {
    let r = analyze(&parse(demo_json()).unwrap()).unwrap();
    assert_eq!(r.entries, 7);
    assert_eq!(r.donations, 18300.0);
    assert_eq!(r.expenses, 9100.0);
    assert_eq!(r.balance, 9200.0);
    assert_eq!(r.unidentified_count, 1);
    assert_eq!(r.largest_donor, "Local Bakery Ltd");
    assert_eq!(r.transparency_score, 96);
    assert!(report_json(&r).contains("ara1551"));
}
#[test]
fn invalid_entries() {
    assert!(analyze(&parse(r#"{"entries":[]}"#).unwrap()).is_err());
    assert!(analyze(&parse(r#"{"entries":[{"kind":"gift","amount":1}]}"#).unwrap()).is_err());
    assert!(analyze(&parse(r#"{"entries":[{"kind":"donation","amount":-5}]}"#).unwrap()).is_err());
}
#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("#a3e635"));
}
#[test]
fn trilingual_page_and_readmes() {
    for tok in ["\"en\"", "\"pt\"", "\"es\"", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(tok), "page missing {}", tok);
    }
    for key in ["title", "run", "disclaimer", "heroTitle"] {
        assert!(PAGE.matches(&format!("\"{}\"", key)).count() >= 3, "key {}", key);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        assert!(std::path::Path::new(f).exists(), "missing {}", f);
    }
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
}
