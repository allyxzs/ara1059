use ara1059::grafico::demo_grafico;
use ara1059::json::{self, Value};
use ara1059::nucleo::{demo_json, demo_scenario, Scenario};
use ara1059::web::{handle, PAGE};

#[test]
fn demo_recovers_expected_tonnes() {
    let r = demo_scenario().simulate().unwrap();
    // total = 120000 * 1.05 * 365 / 1000 = 45990 t
    assert!((r.total_t - 45990.0).abs() < 0.01);
    assert!(r.recovered_t > 15000.0 && r.recovered_t < 16500.0, "{}", r.recovered_t);
    assert!((r.recovered_t + r.landfill_t - r.total_t).abs() < 0.01);
    assert!(r.co2_avoided_t > 0.0);
    assert_eq!(r.materials.len(), 5);
}

#[test]
fn more_participation_recovers_more() {
    let mut s = demo_scenario();
    let base = s.simulate().unwrap().recovered_t;
    s.participation_pct = 90.0;
    assert!(s.simulate().unwrap().recovered_t > base);
    s.participation_pct = 0.0;
    assert_eq!(s.simulate().unwrap().recovered_t, 0.0);
}

#[test]
fn validation_rejects_bad_inputs() {
    let mut s = demo_scenario();
    s.participation_pct = 140.0;
    assert!(s.simulate().is_err());
    let mut s = demo_scenario();
    s.materials[0].share = 0.9;
    assert!(s.simulate().is_err()); // shares sum > 1
    let mut s = demo_scenario();
    s.population = 0.0;
    assert!(s.simulate().is_err());
}

#[test]
fn scenario_from_json_roundtrip() {
    let v = json::parse(r#"{"population":50000,"waste_kg_per_person_day":0.9,
        "participation_pct":50,"sorting_pct":80,
        "materials":[{"name":"Glass","share":0.1,"recovery":0.9,"co2_factor":0.3}]}"#).unwrap();
    let s = Scenario::from_json(&v).unwrap();
    let r = s.simulate().unwrap();
    assert!((r.total_t - 16425.0).abs() < 0.01);
    assert!(json::parse("{bad json").is_err());
}

#[test]
fn demo_json_is_valid_and_deterministic() {
    assert_eq!(demo_json(), demo_json());
    let v = json::parse(&demo_json()).unwrap();
    assert!(v.get("result").and_then(|r| r.get("recovered_t")).is_some());
}

#[test]
fn grafico_is_deterministic_svg() {
    let a = demo_grafico();
    assert_eq!(a, demo_grafico());
    assert!(a.starts_with("<svg") && a.contains("#2dd4bf"));
}

#[test]
fn api_health_demo_and_simulate() {
    let (st, _, body) = handle("GET", "/api/health", "");
    assert!(st.starts_with("200") && body.contains("\"agente\":\"ara1059\"") && body.contains("10590"));
    let (st, _, body) = handle("GET", "/api/demo", "");
    assert!(st.starts_with("200") && json::parse(&body).is_ok());
    let payload = r#"{"population":10000,"waste_kg_per_person_day":1.0,"participation_pct":100,
        "sorting_pct":100,"materials":[{"name":"Metal","share":0.1,"recovery":1.0,"co2_factor":1.8}]}"#;
    let (st, _, body) = handle("POST", "/api/simulate", payload);
    assert!(st.starts_with("200"));
    let v = json::parse(&body).unwrap();
    assert!((v.get("recovered_t").and_then(|x| x.as_f64()).unwrap() - 365.0).abs() < 0.01);
    let (st, _, _) = handle("POST", "/api/simulate", "{nope");
    assert!(st.starts_with("400"));
    let (st, _, _) = handle("GET", "/nope", "");
    assert!(st.starts_with("404"));
}

#[test]
fn page_is_trilingual_with_equal_keys() {
    assert!(PAGE.contains("data-lang=\"en\"") && PAGE.contains("data-lang=\"pt\"") && PAGE.contains("data-lang=\"es\""));
    assert!(PAGE.contains("localStorage") && PAGE.contains("ara1059-lang"));
    let start = PAGE.find("/*I18N_START*/").unwrap() + "/*I18N_START*/".len();
    let end = PAGE.find("/*I18N_END*/").unwrap();
    let v = json::parse(&PAGE[start..end]).unwrap();
    let keys = |lang: &str| match v.get(lang) {
        Some(Value::Obj(m)) => m.keys().cloned().collect::<Vec<_>>(),
        _ => panic!("missing {lang} dictionary"),
    };
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    assert!(keys("en").len() >= 15);
}

#[test]
fn readmes_exist_and_cross_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap_or_else(|_| panic!("missing {f}"));
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{f} must cross-link");
        assert!(text.contains("assets/demo.gif"), "{f} must show demo.gif");
    }
}
