//! Seafood Freshness Guide core: freshness score, verdict, safe hours.

use crate::json::{num, txt, Req, Value};

pub struct Resultado {
    pub headline: String,
    pub hero_pct: f64,
    pub hero_label: String,
    pub kpi_values: [String; 4],
    pub rows: Vec<(String, String, String)>,
    pub chart: Vec<(String, f64)>,
    pub freshness: f64,
    pub verdict: String,
    pub safe_hours: f64,
    pub cook_temp_c: f64,
}

pub fn demo_request() -> Req {
    vec![
        ("species".into(), Value::Str("sea bass".into())),
        ("form".into(), Value::Str("whole".into())),
        ("days_since_catch".into(), Value::Num(1.0)),
        ("storage_temp_c".into(), Value::Num(1.0)),
        ("eyes_score".into(), Value::Num(9.0)),
        ("smell_score".into(), Value::Num(9.0)),
    ]
}

fn shelf_days(form: &str) -> Result<f64, String> {
    match form {
        "whole" => Ok(3.0),
        "fillet" => Ok(2.0),
        "shellfish" => Ok(1.5),
        other => Err(format!("unknown form {} (whole|fillet|shellfish)", other)),
    }
}

pub fn analisar(req: &Req) -> Result<Resultado, String> {
    let species = txt(req, "species")?;
    let form = txt(req, "form")?;
    let days = num(req, "days_since_catch")?;
    let temp = num(req, "storage_temp_c")?;
    let eyes = num(req, "eyes_score")?;
    let smell = num(req, "smell_score")?;
    if !(0.0..=14.0).contains(&days) {
        return Err("days_since_catch must be 0-14".into());
    }
    if !(-25.0..=30.0).contains(&temp) {
        return Err("storage_temp_c must be -25..30".into());
    }
    if !(0.0..=10.0).contains(&eyes) || !(0.0..=10.0).contains(&smell) {
        return Err("eyes_score and smell_score must be 0-10".into());
    }
    let shelf = shelf_days(&form)?;
    let warm = (temp - 2.0).max(0.0);
    let freshness = (100.0 - days / shelf * 55.0 - warm * 6.0 - (10.0 - eyes) * 2.2
        - (10.0 - smell) * 2.8)
        .clamp(0.0, 100.0);
    let verdict = if freshness >= 75.0 {
        "excellent — cook today"
    } else if freshness >= 55.0 {
        "cook now, do not store"
    } else if freshness >= 35.0 {
        "risky — when in doubt, throw it out"
    } else {
        "do not eat"
    }
    .to_string();
    let temp_factor = 0.5f64.powf(warm / 5.0);
    let safe_hours = if freshness < 35.0 {
        0.0
    } else {
        ((shelf - days).max(0.0) * 24.0 * temp_factor).min(96.0)
    };
    let cook_temp_c = if form == "shellfish" { 74.0 } else { 63.0 };
    let rows = vec![
        ("Eyes".into(), format!("{:.0}/10", eyes),
         "Bright, clear, bulging eyes = fresh. Cloudy or sunken = old.".into()),
        ("Smell".into(), format!("{:.0}/10", smell),
         "Should smell of the sea. Ammonia or sour smell: throw it out.".into()),
        ("Storage".into(), format!("{:.0} °C · {:.0} d since catch", temp, days),
         "Keep at 0-2 °C on ice, away from ready-to-eat food.".into()),
        ("Safe window".into(), format!("{:.0} h left", safe_hours),
         "Estimate only — your nose outranks this guide.".into()),
        ("Cook to".into(), format!("{:.0} °C internal", cook_temp_c),
         "Fish flakes and turns opaque; shellfish shells open (discard closed ones).".into()),
        ("Freeze option".into(), "-18 °C".into(),
         "Freeze on day one if plans change; quality drops after thawing.".into()),
    ];
    Ok(Resultado {
        headline: format!("{} ({}) — {}", species, form, verdict),
        hero_pct: freshness,
        hero_label: format!("freshness {:.0}/100 · {}", freshness, verdict),
        kpi_values: [
            format!("{:.0}/100", freshness),
            verdict.split(" — ").next().unwrap_or("").to_string(),
            format!("{:.0} h", safe_hours),
            format!("{:.0} °C", cook_temp_c),
        ],
        rows,
        chart: vec![
            ("freshness".into(), freshness),
            ("eyes x10".into(), eyes * 10.0),
            ("smell x10".into(), smell * 10.0),
            ("safe hours (cap 96)".into(), safe_hours / 96.0 * 100.0),
        ],
        freshness,
        verdict,
        safe_hours,
        cook_temp_c,
    })
}

pub fn print_result(res: &Resultado) {
    println!("{}", res.headline);
    for (label, value, note) in &res.rows {
        println!("{:<16} {:<28} {}", label, value, note);
    }
    println!(
        "freshness {:.0}/100 · {} · safe {:.0} h · cook to {:.0} °C",
        res.freshness, res.verdict, res.safe_hours, res.cook_temp_c
    );
}
