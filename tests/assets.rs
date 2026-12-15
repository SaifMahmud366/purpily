use purpily::ui::theme::ThemeKind;

const BRAND_SVG: &[u8] = include_bytes!("../assets/brand/purpily-icon.svg");
const BRAND_ICO: &[u8] = include_bytes!("../assets/brand/purpily-icon.ico");
const BRAND_RGBA: &[u8] = include_bytes!("../assets/brand/purpily-icon-128.rgba");
const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Lato-Regular.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/Lato-Bold.ttf");

#[test]
fn brand_svg_is_preserved_at_its_new_home() {
    assert!(BRAND_SVG.starts_with(b"<svg"));
    assert!(BRAND_SVG.windows(6).any(|window| window == b"</svg>"));
}

#[test]
fn windows_icon_is_a_valid_ico_container() {
    assert!(BRAND_ICO.len() > 22);
    assert_eq!(&BRAND_ICO[..4], &[0, 0, 1, 0]);
    let image_count = u16::from_le_bytes([BRAND_ICO[4], BRAND_ICO[5]]);
    assert!(image_count >= 4);
}

#[test]
fn runtime_icon_matches_expected_rgba_dimensions() {
    assert_eq!(BRAND_RGBA.len(), 128 * 128 * 4);
}

#[test]
fn bundled_fonts_are_true_type_files() {
    for font in [FONT_REGULAR, FONT_BOLD] {
        assert!(font.len() > 100_000);
        assert_eq!(&font[..4], &[0x00, 0x01, 0x00, 0x00]);
    }
}

#[test]
fn all_symbolic_icons_are_svg_documents() {
    let icons: &[(&str, &[u8])] = &[
        ("folder", include_bytes!("../assets/icons/folder.svg")),
        ("sun", include_bytes!("../assets/icons/sun.svg")),
        ("moon", include_bytes!("../assets/icons/moon.svg")),
        ("settings", include_bytes!("../assets/icons/settings.svg")),
        (
            "fullscreen",
            include_bytes!("../assets/icons/fullscreen.svg"),
        ),
        (
            "fullscreen-exit",
            include_bytes!("../assets/icons/fullscreen-exit.svg"),
        ),
        (
            "arrow-left",
            include_bytes!("../assets/icons/arrow-left.svg"),
        ),
        ("close", include_bytes!("../assets/icons/close.svg")),
        ("check", include_bytes!("../assets/icons/check.svg")),
    ];

    for (name, bytes) in icons {
        assert!(
            bytes.starts_with(b"<svg"),
            "{name}.svg should be an SVG document"
        );
    }
}

#[test]
fn theme_labels_are_human_readable() {
    assert_eq!(ThemeKind::Light.label(), "Light");
    assert_eq!(ThemeKind::Dark.label(), "Dark");
}
