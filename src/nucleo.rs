//! Electromagnetic spectrum explorer core.
pub const C: f64 = 299_792_458.0;
pub const H: f64 = 6.626_070_15e-34;
pub const EV: f64 = 1.602_176_634e-19;
#[derive(Debug, Clone)]
pub struct Band { pub name:&'static str, pub telescope:&'static str, pub atmosphere:&'static str, pub example:&'static str }
pub fn band_for(wavelength_m:f64)->Band{
    if wavelength_m < 1e-11 { Band{name:"gamma",telescope:"space gamma-ray telescope",atmosphere:"blocked",example:"pair-conversion telescope"} }
    else if wavelength_m < 1e-8 { Band{name:"x-ray",telescope:"space X-ray observatory",atmosphere:"blocked",example:"grazing-incidence mirrors"} }
    else if wavelength_m < 4e-7 { Band{name:"ultraviolet",telescope:"space UV telescope",atmosphere:"mostly blocked",example:"UV spectrograph"} }
    else if wavelength_m < 7e-7 { Band{name:"visible",telescope:"optical telescope",atmosphere:"transparent window",example:"reflector with CCD"} }
    else if wavelength_m < 1e-3 { Band{name:"infrared",telescope:"infrared telescope (dry site or space)",atmosphere:"partial windows",example:"cryogenic detector array"} }
    else if wavelength_m < 0.1 { Band{name:"microwave",telescope:"millimetre/submillimetre array",atmosphere:"partial windows",example:"interferometer dishes"} }
    else { Band{name:"radio",telescope:"radio dish / antenna array",atmosphere:"transparent window",example:"parabolic dish"} }
}
#[derive(Debug, Clone)]
pub struct Exploration { pub wavelength_m:f64, pub frequency_hz:f64, pub energy_ev:f64, pub band:Band }
pub fn explore_wavelength(wavelength_m:f64)->Result<Exploration,String>{
    if !(wavelength_m>0.0) || !wavelength_m.is_finite() { return Err("wavelength_m must be positive".into()); }
    let frequency_hz=C/wavelength_m;
    Ok(Exploration{wavelength_m,frequency_hz,energy_ev:H*frequency_hz/EV,band:band_for(wavelength_m)})
}
pub fn explore_frequency(frequency_hz:f64)->Result<Exploration,String>{
    if !(frequency_hz>0.0) || !frequency_hz.is_finite() { return Err("frequency_hz must be positive".into()); }
    explore_wavelength(C/frequency_hz)
}
pub fn demo_rows()->Vec<(&'static str,Exploration)>{
    [("HI 21 cm line",0.211),("CMB peak",1.9e-3),("thermal infrared",1e-5),("green light",5e-7),
     ("ultraviolet",2e-7),("X-ray",1e-9),("gamma ray",1e-12)]
     .iter().map(|(label,w)|(*label,explore_wavelength(*w).unwrap())).collect()
}
pub fn esc(s:&str)->String{ s.replace('\\',"\\\\").replace('"',"\\\"") }
pub fn exploration_json(label:&str,e:&Exploration)->String{
    format!("{{\"label\":\"{}\",\"wavelength_m\":{:e},\"frequency_hz\":{:e},\"energy_ev\":{:e},\"band\":\"{}\",\"telescope\":\"{}\",\"atmosphere\":\"{}\",\"example\":\"{}\"}}",
      esc(label),e.wavelength_m,e.frequency_hz,e.energy_ev,e.band.name,esc(e.band.telescope),e.band.atmosphere,esc(e.band.example))
}
pub fn demo_json()->String{
    let rows:Vec<String>=demo_rows().iter().map(|(l,e)|exploration_json(l,e)).collect();
    format!("{{\"agent\":\"ara1435\",\"reference_date\":\"2026-12-18\",\"rows\":[{}],\"summary\":{{\"bands\":7,\"span\":\"radio to gamma\",\"visible_energy_ev\":2.48,\"radio_window\":\"transparent\"}}}}",rows.join(","))
}
/// Extract a numeric field from a flat JSON object (stdlib only, tolerant).
pub fn json_number(text:&str,key:&str)->Option<f64>{
    let pat=format!("\"{}\"",key); let start=text.find(&pat)?+pat.len();
    let rest=&text[start..]; let colon=rest.find(':')?; let rest=rest[colon+1..].trim_start();
    let end=rest.find(|c:char| !(c.is_ascii_digit()||matches!(c,'.'|'-'|'+'|'e'|'E'))).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn json_string(text:&str,key:&str)->Option<String>{
    let pat=format!("\"{}\"",key); let start=text.find(&pat)?+pat.len();
    let rest=&text[start..]; let q1=rest.find('"')?; let rest=&rest[q1+1..]; let q2=rest.find('"')?;
    Some(rest[..q2].to_string())
}
