#[test]
fn the_site_ships_its_styles_font_and_license() {
    let page = include_str!("../docs/index.html");
    let styles = include_str!("../docs/tokens.css");
    let font = include_bytes!("../docs/albert-sans.woff2");
    let license = include_str!("../docs/albert-sans-OFL.txt");

    assert!(page.contains(r#"href="tokens.css""#));
    assert!(styles.contains(r#"url("./albert-sans.woff2")"#));
    assert!(font.starts_with(b"wOF2"));
    assert!(license.contains("SIL OPEN FONT LICENSE"));
}
