use iced::Color;
use purpily::ui::theme::{ThemeKind, Tokens};

fn channel(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(color: Color) -> f32 {
    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

fn contrast(a: Color, b: Color) -> f32 {
    let first = luminance(a);
    let second = luminance(b);
    let lighter = first.max(second);
    let darker = first.min(second);

    (lighter + 0.05) / (darker + 0.05)
}

fn assert_contrast(label: &str, kind: ThemeKind, foreground: Color, background: Color, min: f32) {
    let ratio = contrast(foreground, background);
    assert!(
        ratio >= min,
        "{label} in {kind:?} has contrast {ratio:.2}, expected at least {min:.2}"
    );
}

fn check_tokens(kind: ThemeKind, tokens: Tokens) {
    for minimum in [4.5_f32, 7.0_f32] {
        let label = if minimum > 5.0 {
            "large/primary"
        } else {
            "body"
        };

        if minimum > 5.0 {
            assert_contrast(
                &format!("{label} text on background"),
                kind,
                tokens.text_primary,
                tokens.background,
                minimum,
            );
            assert_contrast(
                &format!("{label} text on card"),
                kind,
                tokens.text_primary,
                tokens.card,
                minimum,
            );
        } else {
            assert_contrast(
                &format!("{label} secondary text on background"),
                kind,
                tokens.text_secondary,
                tokens.background,
                minimum,
            );
            assert_contrast(
                &format!("{label} muted text on background"),
                kind,
                tokens.text_muted,
                tokens.background,
                minimum,
            );
            assert_contrast(
                &format!("{label} muted text on card"),
                kind,
                tokens.text_muted,
                tokens.card,
                minimum,
            );
            assert_contrast(
                &format!("{label} accent on card"),
                kind,
                tokens.accent,
                tokens.card,
                minimum,
            );
            assert_contrast(
                &format!("{label} accent on soft accent"),
                kind,
                tokens.accent,
                tokens.accent_soft,
                minimum,
            );
            assert_contrast(
                &format!("{label} text on accent"),
                kind,
                tokens.on_accent,
                tokens.accent,
                minimum,
            );
        }
    }

    assert_contrast(
        "secondary text on card",
        kind,
        tokens.text_secondary,
        tokens.card,
        4.5,
    );
    assert_contrast(
        "secondary text on soft accent",
        kind,
        tokens.text_secondary,
        tokens.accent_soft,
        4.5,
    );
    assert_contrast(
        "primary text on soft accent",
        kind,
        tokens.text_primary,
        tokens.accent_soft,
        7.0,
    );
    assert_contrast(
        "primary text on notice",
        kind,
        tokens.text_primary,
        tokens.notice_background,
        7.0,
    );
    assert_contrast(
        "hover text on accent",
        kind,
        tokens.on_accent,
        tokens.accent_hover,
        4.5,
    );
    assert_contrast(
        "pressed text on accent",
        kind,
        tokens.on_accent,
        tokens.accent_pressed,
        4.5,
    );
}

#[test]
fn light_theme_is_readable() {
    check_tokens(ThemeKind::Light, ThemeKind::Light.tokens());
}

#[test]
fn dark_theme_is_readable() {
    check_tokens(ThemeKind::Dark, ThemeKind::Dark.tokens());
}
