use crate::json::esc;
use crate::nucleo::Resultado;

pub fn grafico_svg(res: &Resultado) -> String {
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 360\">\n");
    s.push_str("<rect width=\"720\" height=\"360\" fill=\"#070b14\"/>\n");
    s.push_str("<text x=\"36\" y=\"48\" fill=\"#eef4fb\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\">ARA 1919 — Seafood Freshness Guide</text>\n");
    for (i, (label, value)) in res.chart.iter().enumerate() {
        let y = 92 + i * 62;
        let w = (value.clamp(0.0, 100.0) * 4.6) as i64;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" fill=\"#a9bccd\" font-family=\"sans-serif\" font-size=\"16\">{}</text>\n",
            y + 20,
            esc(label)
        ));
        s.push_str(&format!(
            "<rect x=\"36\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"#f87171\"/>\n",
            y + 28,
            w.max(8)
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" fill=\"#eef4fb\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"700\">{:.0}</text>\n",
            48 + w.max(8),
            y + 45,
            value
        ));
    }
    s.push_str("</svg>\n");
    s
}
