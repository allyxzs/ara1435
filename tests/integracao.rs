use ara1435::nucleo::*;
use ara1435::grafico::grafico_svg;
use ara1435::web::PAGE;
#[test] fn bands_boundaries(){
    assert_eq!(band_for(0.211).name,"radio"); assert_eq!(band_for(1.9e-3).name,"microwave");
    assert_eq!(band_for(5e-7).name,"visible"); assert_eq!(band_for(1e-9).name,"x-ray");
    assert_eq!(band_for(1e-12).name,"gamma");
}
#[test] fn photon_energy_visible(){
    let e=explore_wavelength(5e-7).unwrap();
    assert!((e.energy_ev-2.48).abs()<0.02, "{}", e.energy_ev);
    assert!((e.frequency_hz-5.996e14).abs()<1e12);
}
#[test] fn frequency_roundtrip_and_invalid(){
    let e=explore_frequency(1.4204e9).unwrap(); assert_eq!(e.band.name,"radio");
    assert!(explore_wavelength(0.0).is_err()); assert!(explore_frequency(-1.0).is_err());
}
#[test] fn demo_and_grafico(){ assert_eq!(demo_rows().len(),7); assert_eq!(grafico_svg(),grafico_svg()); assert!(grafico_svg().contains("gamma")); }
#[test] fn trilingual_page_and_readmes(){
    for t in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1435-lang"]{ assert!(PAGE.contains(t),"{}",t); }
    // same i18n keys: count key occurrences per language block markers
    for key in ["subtitle","wavelength","frequency","run","demo","results","privacy","limits","hint"]{
        assert_eq!(PAGE.matches(&format!("\"{}\":",key)).count(),3,"key {}",key);
    }
    for f in ["README.md","README.pt-BR.md","README.es.md"]{
        let text=std::fs::read_to_string(f).unwrap();
        for other in ["README.md","README.pt-BR.md","README.es.md"]{ assert!(text.contains(other)); }
    }
}
