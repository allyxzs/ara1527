use crate::nucleo;
pub fn grafico_svg() -> String {
    let out = nucleo::compute(&nucleo::demo_input()).unwrap();
    let max = out.shares.iter().map(|s| s.amount).fold(1.0_f64, f64::max);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\"><rect width=\"100%\" height=\"100%\" fill=\"#0b1220\"/><text x=\"24\" y=\"38\" fill=\"#eef2f7\" font-size=\"20\" font-weight=\"bold\">ARA 1527 · Inheritance Share Calculator</text>", 90 + out.shares.len() * 44);
    for (i, sh) in out.shares.iter().enumerate() {
        let y = 62 + i * 44; let w = (430.0 * sh.amount / max).round() as i64;
        s += &format!("<text x=\"24\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"13\">{}</text><rect x=\"230\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"7\" fill=\"#d6c48f\"/><text x=\"{}\" y=\"{}\" fill=\"#eef2f7\" font-size=\"13\">{:.0}</text>",
            y + 16, crate::json::esc(&sh.label), y, w, 240 + w, y + 16, sh.amount);
    }
    s + "</svg>\n"
}
