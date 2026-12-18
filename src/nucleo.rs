//! Inheritance share estimator. Simplified planning model, not legal advice:
//! net estate = estate - debts; a disposable part (<=50%) may go to a will
//! beneficiary; the reserved remainder is split among necessary heirs.
use crate::json;
#[derive(Debug, Clone)]
pub struct Input { pub estate: f64, pub debts: f64, pub spouse: bool, pub children: i64,
    pub parents: i64, pub disposable_pct: f64, pub beneficiary: String }
#[derive(Debug, Clone)]
pub struct Share { pub label: String, pub amount: f64, pub pct: f64 }
#[derive(Debug, Clone)]
pub struct Output { pub net: f64, pub disposable: f64, pub reserved: f64,
    pub shares: Vec<Share>, pub unassigned: f64 }
pub fn parse(s: &str) -> Input {
    Input { estate: json::get_f64(s, "estateValue").unwrap_or(0.0),
        debts: json::get_f64(s, "debts").unwrap_or(0.0),
        spouse: json::get_bool(s, "hasSpouse"),
        children: json::get_f64(s, "children").unwrap_or(0.0) as i64,
        parents: json::get_f64(s, "parentsAlive").unwrap_or(0.0) as i64,
        disposable_pct: json::get_f64(s, "disposablePctToWill").unwrap_or(0.0),
        beneficiary: json::get_str(s, "willBeneficiary").unwrap_or_else(|| "Will beneficiary".into()) }
}
pub fn demo_input() -> Input { Input { estate: 900000.0, debts: 60000.0, spouse: true,
    children: 3, parents: 0, disposable_pct: 20.0, beneficiary: "Biblioteca do bairro".into() } }
pub fn compute(inp: &Input) -> Result<Output, String> {
    if inp.estate < 0.0 || inp.debts < 0.0 { return Err("estateValue and debts must be >= 0".into()); }
    if inp.children < 0 { return Err("children must be >= 0".into()); }
    if !(0..=2).contains(&inp.parents) { return Err("parentsAlive must be 0, 1 or 2".into()); }
    if !(0.0..=50.0).contains(&inp.disposable_pct) {
        return Err("disposablePctToWill must be between 0 and 50 (reserved half)".into()); }
    let net = (inp.estate - inp.debts).max(0.0);
    let disposable = net * inp.disposable_pct / 100.0;
    let reserved = net - disposable;
    let mut shares: Vec<Share> = Vec::new();
    let push = |label: String, amount: f64, shares: &mut Vec<Share>| {
        if amount > 0.0 { shares.push(Share { label, amount, pct: if net > 0.0 { 100.0 * amount / net } else { 0.0 } }); } };
    if disposable > 0.0 { push(inp.beneficiary.clone(), disposable, &mut shares); }
    let mut unassigned = 0.0;
    if inp.children > 0 {
        let heads = inp.children + if inp.spouse { 1 } else { 0 };
        let each = reserved / heads as f64;
        if inp.spouse { push("Spouse".into(), each, &mut shares); }
        for i in 1..=inp.children { push(format!("Child {}", i), each, &mut shares); }
    } else if inp.spouse && inp.parents > 0 {
        push("Spouse".into(), reserved / 2.0, &mut shares);
        for i in 1..=inp.parents { push(format!("Parent {}", i), reserved / 2.0 / inp.parents as f64, &mut shares); }
    } else if inp.spouse { push("Spouse".into(), reserved, &mut shares); }
    else if inp.parents > 0 {
        for i in 1..=inp.parents { push(format!("Parent {}", i), reserved / inp.parents as f64, &mut shares); }
    } else { unassigned = reserved; }
    Ok(Output { net, disposable, reserved, shares, unassigned })
}
pub fn to_json(inp: &Input, out: &Output) -> String {
    let shares: Vec<String> = out.shares.iter().map(|s| format!(
        "{{\"label\":\"{}\",\"amount\":{:.2},\"pct\":{:.2}}}", json::esc(&s.label), s.amount, s.pct)).collect();
    let bars: Vec<String> = out.shares.iter().map(|s| format!(
        "{{\"label\":\"{}\",\"value\":{:.0}}}", json::esc(&s.label), s.amount)).collect();
    format!("{{\"input\":{{\"estateValue\":{},\"debts\":{},\"hasSpouse\":{},\"children\":{},\"parentsAlive\":{},\"disposablePctToWill\":{},\"willBeneficiary\":\"{}\"}},\"netEstate\":{:.2},\"disposablePart\":{:.2},\"reservedPart\":{:.2},\"shares\":[{}],\"unassigned\":{:.2},\"bars\":[{}],\"notes\":[\"Simplified planning estimate only, not legal advice; marital regime, wills, taxes and local law change real shares.\"]}}",
        inp.estate, inp.debts, inp.spouse, inp.children, inp.parents, inp.disposable_pct,
        json::esc(&inp.beneficiary), out.net, out.disposable, out.reserved,
        shares.join(","), out.unassigned, bars.join(","))
}
