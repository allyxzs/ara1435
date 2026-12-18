pub fn grafico_svg()->String{
    let bands=[("radio","#b45309"),("microwave","#f59e0b"),("infrared","#ef4444"),("visible","#22c55e"),("UV","#38bdf8"),("X-ray","#818cf8"),("gamma","#e879f9")];
    let mut s=String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"980\" height=\"360\" viewBox=\"0 0 980 360\"><rect width=\"980\" height=\"360\" fill=\"#070b16\"/><text x=\"30\" y=\"44\" fill=\"#fff\" font-size=\"24\" font-weight=\"bold\">ARA 1435 · electromagnetic spectrum (log scale)</text>");
    for (i,(name,color)) in bands.iter().enumerate(){
        let x=30+i*132;
        s+=&format!("<rect x=\"{}\" y=\"90\" width=\"124\" height=\"120\" rx=\"16\" fill=\"{}\"/><text x=\"{}\" y=\"245\" fill=\"#fde68a\" font-size=\"17\">{}</text>",x,color,x+8,name);
    }
    s+="<text x=\"30\" y=\"300\" fill=\"#cbd5e1\" font-size=\"17\">long wavelength / low energy  →  short wavelength / high energy</text></svg>\n";
    s
}
