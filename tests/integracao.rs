use ara1919::json::{self, Value};
use ara1919::nucleo::{analisar, demo_request};

fn req(form: &str, days: f64, temp: f64, eyes: f64, smell: f64) -> Vec<(String, Value)> {
    vec![
        ("species".into(), Value::Str("test fish".into())),
        ("form".into(), Value::Str(form.into())),
        ("days_since_catch".into(), Value::Num(days)),
        ("storage_temp_c".into(), Value::Num(temp)),
        ("eyes_score".into(), Value::Num(eyes)),
        ("smell_score".into(), Value::Num(smell)),
    ]
}

#[test]
fn demo_sea_bass_is_excellent() {
    let r = analisar(&demo_request()).unwrap();
    assert!(r.freshness >= 75.0, "freshness {}", r.freshness);
    assert!(r.verdict.contains("excellent"));
    assert_eq!(r.cook_temp_c, 63.0);
}

#[test]
fn old_warm_fish_is_do_not_eat() {
    let r = analisar(&req("fillet", 4.0, 9.0, 3.0, 2.0)).unwrap();
    assert!(r.freshness < 35.0);
    assert_eq!(r.verdict, "do not eat");
    assert_eq!(r.safe_hours, 0.0);
}

#[test]
fn shellfish_cooks_hotter_and_spoils_faster() {
    let s = analisar(&req("shellfish", 0.5, 1.0, 9.0, 9.0)).unwrap();
    let w = analisar(&req("whole", 0.5, 1.0, 9.0, 9.0)).unwrap();
    assert_eq!(s.cook_temp_c, 74.0);
    assert!(s.safe_hours < w.safe_hours);
}

#[test]
fn warm_storage_cuts_safe_hours() {
    let cold = analisar(&req("whole", 1.0, 1.0, 9.0, 9.0)).unwrap();
    let warm = analisar(&req("whole", 1.0, 8.0, 9.0, 9.0)).unwrap();
    assert!(warm.safe_hours < cold.safe_hours);
    assert!(warm.freshness < cold.freshness);
}

#[test]
fn bad_smell_drags_score_down() {
    let good = analisar(&req("whole", 1.0, 1.0, 9.0, 9.0)).unwrap();
    let bad = analisar(&req("whole", 1.0, 1.0, 9.0, 3.0)).unwrap();
    assert!(good.freshness - bad.freshness > 15.0);
}

#[test]
fn rejects_bad_input() {
    assert!(analisar(&req("canned", 1.0, 1.0, 9.0, 9.0)).is_err());
    assert!(analisar(&req("whole", 1.0, 1.0, 11.0, 9.0)).is_err());
    assert!(analisar(&req("whole", -1.0, 1.0, 9.0, 9.0)).is_err());
}

#[test]
fn parses_example_json() {
    let raw = std::fs::read_to_string(format!("{}/exemplo/pescado.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let r = analisar(&json::parse(&raw).unwrap()).unwrap();
    assert!(r.freshness >= 75.0);
}

#[test]
fn trilingual_page_and_readmes() {
    let page = ara1919::web::PAGE;
    for lang in ["\"en\":{", "\"pt\":{", "\"es\":{"] {
        assert!(page.contains(lang), "missing dictionary {}", lang);
    }
    for key in ["title","subtitle","hero","results","try","tryhint","run","ok","err","limits","k1","k2","k3","k4"] {
        let needle = format!("\"{}\":\"", key);
        assert_eq!(page.matches(&needle).count(), 3, "key {} must exist in en/pt/es", key);
    }
    assert!(page.contains("data-lang=\"en\"") && page.contains("data-lang=\"pt\"") && page.contains("data-lang=\"es\""));
    assert!(page.contains("localStorage") && page.contains("ara1919-lang"));
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).expect(f);
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{} must link translations", f);
        assert!(txt.contains("assets/demo.gif"), "{} must show demo.gif", f);
    }
}
