use ara1527::{grafico, nucleo, web};
#[test]
fn demo_shares_sum_to_net() {
    let out = nucleo::compute(&nucleo::demo_input()).unwrap();
    assert_eq!(out.net, 840000.0);
    let sum: f64 = out.shares.iter().map(|s| s.amount).sum();
    assert!((sum - out.net).abs() < 0.01);
    assert_eq!(out.shares.len(), 5); // beneficiary + spouse + 3 children
}
#[test]
fn spouse_and_parents_split_reserved() {
    let mut inp = nucleo::demo_input();
    inp.children = 0; inp.parents = 2; inp.disposable_pct = 0.0;
    let out = nucleo::compute(&inp).unwrap();
    assert_eq!(out.shares.len(), 3);
    assert!((out.shares[0].amount - out.net / 2.0).abs() < 0.01);
}
#[test]
fn no_heirs_leaves_unassigned_and_validation() {
    let mut inp = nucleo::demo_input();
    inp.spouse = false; inp.children = 0; inp.parents = 0; inp.disposable_pct = 0.0;
    assert_eq!(nucleo::compute(&inp).unwrap().unassigned, 840000.0);
    inp.disposable_pct = 60.0; assert!(nucleo::compute(&inp).is_err());
    inp.disposable_pct = 0.0; inp.parents = 3; assert!(nucleo::compute(&inp).is_err());
}
#[test]
fn debts_above_estate_floor_at_zero() {
    let mut inp = nucleo::demo_input(); inp.debts = 9999999.0;
    assert_eq!(nucleo::compute(&inp).unwrap().net, 0.0);
}
#[test]
fn grafico_deterministic_and_page_trilingual() {
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1527-lang"] {
        assert!(web::PAGINA.contains(s), "{}", s);
    }
    // same i18n keys: each dictionary carries the same field labels count
    let count = |pat: &str| web::PAGINA.matches(pat).count();
    assert_eq!(count("\"f_estateValue\":"), 3);
    assert_eq!(count("\"disclaimer\":"), 3);
}
#[test]
fn readmes_exist_and_cross_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        for l in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(t.contains(l), "{} {}", f, l);
        }
    }
}
