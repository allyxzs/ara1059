//! Recycling scenario simulation core.
//!
//! Model (transparent, deliberately simple): yearly waste = population x
//! kg/person/day x 365. For each material, recovered tonnes = total x share
//! x participation x sorting efficiency x material recovery rate. Avoided
//! CO2e = recovered x a per-material factor (t CO2e per tonne recovered).
//! These are planning estimates, not measured emissions.
use crate::json::{escape, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: String,
    pub share: f64,        // fraction of total waste, 0..=1
    pub recovery: f64,     // fraction actually recovered after sorting, 0..=1
    pub co2_factor: f64,   // t CO2e avoided per tonne recovered (estimate)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scenario {
    pub population: f64,
    pub waste_kg_per_person_day: f64,
    pub participation_pct: f64, // households taking part, 0..=100
    pub sorting_pct: f64,       // sorting plant efficiency, 0..=100
    pub materials: Vec<Material>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialResult {
    pub name: String,
    pub generated_t: f64,
    pub recovered_t: f64,
    pub co2_avoided_t: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Result_ {
    pub total_t: f64,
    pub recovered_t: f64,
    pub landfill_t: f64,
    pub co2_avoided_t: f64,
    pub diversion_pct: f64,
    pub materials: Vec<MaterialResult>,
}

fn num(v: &Value, key: &str) -> Result<f64, String> {
    v.get(key).and_then(|x| x.as_f64()).ok_or_else(|| format!("missing numeric field '{key}'"))
}

impl Scenario {
    pub fn from_json(v: &Value) -> Result<Scenario, String> {
        let mats = v.get("materials").and_then(|m| m.as_arr())
            .ok_or("missing 'materials' array")?;
        let mut materials = Vec::new();
        for m in mats {
            materials.push(Material {
                name: m.get("name").and_then(|x| x.as_str()).unwrap_or("material").to_string(),
                share: num(m, "share")?,
                recovery: num(m, "recovery")?,
                co2_factor: num(m, "co2_factor")?,
            });
        }
        Ok(Scenario {
            population: num(v, "population")?,
            waste_kg_per_person_day: num(v, "waste_kg_per_person_day")?,
            participation_pct: num(v, "participation_pct")?,
            sorting_pct: num(v, "sorting_pct")?,
            materials,
        })
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(self.population > 0.0) { return Err("population must be > 0".into()); }
        if !(self.waste_kg_per_person_day > 0.0 && self.waste_kg_per_person_day <= 10.0) {
            return Err("waste_kg_per_person_day must be in (0, 10]".into());
        }
        for (label, pct) in [("participation_pct", self.participation_pct), ("sorting_pct", self.sorting_pct)] {
            if !(0.0..=100.0).contains(&pct) { return Err(format!("{label} must be 0..=100")); }
        }
        if self.materials.is_empty() { return Err("materials must not be empty".into()); }
        let mut share_sum = 0.0;
        for m in &self.materials {
            if !(0.0..=1.0).contains(&m.share) { return Err(format!("share of {} must be 0..=1", m.name)); }
            if !(0.0..=1.0).contains(&m.recovery) { return Err(format!("recovery of {} must be 0..=1", m.name)); }
            if m.co2_factor < 0.0 { return Err(format!("co2_factor of {} must be >= 0", m.name)); }
            share_sum += m.share;
        }
        if share_sum > 1.0001 { return Err(format!("material shares sum to {share_sum:.3} (> 1)")); }
        Ok(())
    }

    pub fn simulate(&self) -> Result<Result_, String> {
        self.validate()?;
        let total_t = self.population * self.waste_kg_per_person_day * 365.0 / 1000.0;
        let reach = (self.participation_pct / 100.0) * (self.sorting_pct / 100.0);
        let mut materials = Vec::new();
        let (mut recovered_t, mut co2_avoided_t) = (0.0, 0.0);
        for m in &self.materials {
            let generated_t = total_t * m.share;
            let rec = generated_t * reach * m.recovery;
            let co2 = rec * m.co2_factor;
            recovered_t += rec;
            co2_avoided_t += co2;
            materials.push(MaterialResult { name: m.name.clone(), generated_t, recovered_t: rec, co2_avoided_t: co2 });
        }
        Ok(Result_ {
            total_t,
            recovered_t,
            landfill_t: total_t - recovered_t,
            co2_avoided_t,
            diversion_pct: if total_t > 0.0 { recovered_t / total_t * 100.0 } else { 0.0 },
            materials,
        })
    }
}

pub fn demo_scenario() -> Scenario {
    Scenario {
        population: 120_000.0,
        waste_kg_per_person_day: 1.05,
        participation_pct: 62.0,
        sorting_pct: 78.0,
        materials: vec![
            Material { name: "Paper & cardboard".into(), share: 0.22, recovery: 0.85, co2_factor: 0.9 },
            Material { name: "Plastic".into(), share: 0.16, recovery: 0.55, co2_factor: 1.5 },
            Material { name: "Glass".into(), share: 0.08, recovery: 0.90, co2_factor: 0.3 },
            Material { name: "Metal".into(), share: 0.05, recovery: 0.92, co2_factor: 1.8 },
            Material { name: "Organics (compost)".into(), share: 0.45, recovery: 0.70, co2_factor: 0.5 },
        ],
    }
}

fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

pub fn result_json(r: &Result_) -> String {
    let mats: Vec<String> = r.materials.iter().map(|m| format!(
        "{{\"name\":\"{}\",\"generated_t\":{},\"recovered_t\":{},\"co2_avoided_t\":{}}}",
        escape(&m.name), r2(m.generated_t), r2(m.recovered_t), r2(m.co2_avoided_t))).collect();
    format!("{{\"total_t\":{},\"recovered_t\":{},\"landfill_t\":{},\"co2_avoided_t\":{},\"diversion_pct\":{},\"materials\":[{}]}}",
        r2(r.total_t), r2(r.recovered_t), r2(r.landfill_t), r2(r.co2_avoided_t), r2(r.diversion_pct), mats.join(","))
}

pub fn scenario_json(s: &Scenario) -> String {
    let mats: Vec<String> = s.materials.iter().map(|m| format!(
        "{{\"name\":\"{}\",\"share\":{},\"recovery\":{},\"co2_factor\":{}}}",
        escape(&m.name), m.share, m.recovery, m.co2_factor)).collect();
    format!("{{\"population\":{},\"waste_kg_per_person_day\":{},\"participation_pct\":{},\"sorting_pct\":{},\"materials\":[{}]}}",
        s.population, s.waste_kg_per_person_day, s.participation_pct, s.sorting_pct, mats.join(","))
}

pub fn demo_json() -> String {
    let s = demo_scenario();
    let r = s.simulate().expect("demo scenario is valid");
    format!("{{\"scenario\":{},\"result\":{}}}", scenario_json(&s), result_json(&r))
}

pub fn report(s: &Scenario, r: &Result_) -> String {
    let mut out = format!(
        "Recycling Lab — scenario simulation (estimate)\n\
         Population: {:.0} · waste: {:.2} kg/person/day · participation: {:.0}% · sorting: {:.0}%\n\
         Total waste: {:.1} t/year\n\
         Recovered:   {:.1} t/year ({:.1}% diverted from landfill)\n\
         To landfill: {:.1} t/year\n\
         CO2e avoided (estimate): {:.1} t/year\n\n\
         {:<22} {:>12} {:>12} {:>12}\n",
        s.population, s.waste_kg_per_person_day, s.participation_pct, s.sorting_pct,
        r.total_t, r.recovered_t, r.diversion_pct, r.landfill_t, r.co2_avoided_t,
        "Material", "Generated t", "Recovered t", "CO2e av. t");
    for m in &r.materials {
        out.push_str(&format!("{:<22} {:>12.1} {:>12.1} {:>12.1}\n",
            m.name, m.generated_t, m.recovered_t, m.co2_avoided_t));
    }
    out.push_str("\nNote: planning estimate with fixed factors — not a measured emissions inventory.");
    out
}
