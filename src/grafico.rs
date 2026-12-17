//! Deterministic SVG bar chart: recovered tonnes per material (demo).
use crate::nucleo::{demo_scenario, Result_};

pub fn grafico_svg(r: &Result_) -> String {
    let max = r.materials.iter().map(|m| m.recovered_t).fold(0.0_f64, f64::max).max(1.0);
    let (w, row_h, top) = (880, 64, 96);
    let h = top + row_h * r.materials.len() + 56;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" font-family=\"system-ui,sans-serif\">\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#070b12\"/>\n\
         <text x=\"40\" y=\"48\" fill=\"#eef4f8\" font-size=\"26\" font-weight=\"700\">Recovered tonnes per year by material</text>\n\
         <text x=\"40\" y=\"76\" fill=\"#9db0bd\" font-size=\"15\">ARA 1059 Recycling Lab · demo scenario · estimate</text>\n");
    for (i, m) in r.materials.iter().enumerate() {
        let y = top + i * row_h;
        let bw = (m.recovered_t / max * 520.0).round() as i64;
        s.push_str(&format!(
            "<text x=\"40\" y=\"{}\" fill=\"#eef4f8\" font-size=\"16\">{}</text>\n\
             <rect x=\"40\" y=\"{}\" width=\"520\" height=\"14\" rx=\"7\" fill=\"#ffffff\" opacity=\"0.09\"/>\n\
             <rect x=\"40\" y=\"{}\" width=\"{bw}\" height=\"14\" rx=\"7\" fill=\"#2dd4bf\"/>\n\
             <text x=\"580\" y=\"{}\" fill=\"#2dd4bf\" font-size=\"16\" font-weight=\"700\">{:.1} t</text>\n",
            y + 16, m.name, y + 26, y + 26, y + 38, m.recovered_t));
    }
    s.push_str("</svg>\n");
    s
}

pub fn demo_grafico() -> String {
    let r = demo_scenario().simulate().expect("demo valid");
    grafico_svg(&r)
}
