//! The palette keeps the wallpaper's own colour: hue and chroma stay, only the tone moves to meet contrast.
use orient_core::{
    accessibility::audit,
    colour::{
        color, contrast, foreground, hue_distance, lab_from_rgb, lch, rgb, VIVID_BASE_RATIO,
        VIVID_RAISED_RATIO,
    },
    palette::{generate, supporting_sources, validate},
    text, Colors,
};
use serde_json::{json, Value};

const OWNER: [&str; 5] = ["ec114d", "99122d", "9e2b29", "471211", "6e393c"];
const SEEDS: [&str; 8] = [
    "ec114d", "99122d", "9e2b29", "471211", "6e393c", "47a99a", "67bafb", "f0e2bb",
];
const NINE: [&str; 9] = [
    "frame",
    "surface",
    "surfaceDim",
    "surfaceBright",
    "surfaceContainerLowest",
    "surfaceContainerLow",
    "surfaceContainer",
    "surfaceContainerHigh",
    "surfaceContainerHighest",
];

fn each(mut check: impl FnMut(&str, &str, Colors)) {
    for seed in SEEDS {
        for mode in ["dark", "light"] {
            check(seed, mode, generate(seed, &json!({"mode": mode})).unwrap());
        }
    }
}
fn roles(colors: &Colors, names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|n| text(colors, n).unwrap().to_owned())
        .collect()
}
fn meets(value: &str, grounds: &[String], ratio: f64) -> bool {
    grounds.iter().all(|g| contrast(value, g).unwrap() >= ratio)
}
fn vivid_ok(value: &str, base: &[String], raised: &[String]) -> bool {
    meets(value, base, VIVID_BASE_RATIO)
        && meets(value, raised, VIVID_RAISED_RATIO)
        && contrast(&foreground(value).unwrap(), value).unwrap() >= 4.5
}
/// Every tone strictly nearer the key colour than `found` (with a margin for rounding) fails `ok`.
fn nothing_nearer(key: &str, found: &str, margin: f64, ok: impl Fn(&str) -> bool) {
    let [light, c, h] = lch(key).unwrap();
    let to = lch(found).unwrap()[0];
    let step: f64 = if to >= light { 0.002 } else { -0.002 };
    let mut k: f64 = 0.0;
    while (k * step).abs() < (to - light).abs() - margin {
        let tone = color(light + k * step, c, h);
        assert!(!ok(&tone), "{key}: {tone} is nearer than {found}");
        k += 1.0;
    }
}

#[test]
fn accents_keep_seed_hue_and_chroma() {
    each(|seed, mode, colors| {
        let [_, c, h] = lch(seed).unwrap();
        if c < 0.05 {
            return;
        }
        for role in ["primary", "primaryVivid"] {
            let [_, _, got] = lch(text(&colors, role).unwrap()).unwrap();
            assert!(hue_distance(got, h) <= 2.0, "{seed} {mode} {role}");
        }
        let [l, got, _] = lch(text(&colors, "primaryVivid").unwrap()).unwrap();
        let gamut = lch(&color(l, 1.0, h)).unwrap()[1];
        assert!(
            got >= 0.95 * c.min(gamut),
            "{seed} {mode} chroma {got} of {c}/{gamut}"
        );
    });
}

#[test]
fn vivid_is_the_nearest_tone_meeting_its_floors() {
    each(|seed, mode, colors| {
        let base = roles(&colors, &["frame", "surface"]);
        let raised = roles(&colors, &["surfaceContainerLow", "surfaceContainer"]);
        for role in ["primary", "secondary", "tertiary"] {
            let found = text(&colors, &format!("{role}Vivid")).unwrap();
            assert!(vivid_ok(found, &base, &raised), "{seed} {mode} {role}");
            nothing_nearer(
                text(&colors, &format!("{role}PaletteKeyColor")).unwrap(),
                found,
                0.004,
                |t| vivid_ok(t, &base, &raised),
            );
        }
        let vivid = text(&colors, "primaryVivid").unwrap();
        assert_eq!(
            text(&colors, "onPrimaryVivid").unwrap(),
            foreground(vivid).unwrap()
        );
    });
}

#[test]
fn text_accents_nearest_tone() {
    each(|seed, mode, colors| {
        let nine = roles(&colors, &NINE);
        validate(&colors).unwrap();
        assert_eq!(
            audit(&colors).unwrap()["textPasses"],
            json!(true),
            "{seed} {mode}"
        );
        let primary = text(&colors, "primary").unwrap();
        assert!(meets(primary, &nine, 4.5), "{seed} {mode}");
        // readable() adds a 0.015 contrast margin, worth a few thousandths of tone.
        nothing_nearer(
            text(&colors, "primaryPaletteKeyColor").unwrap(),
            primary,
            0.015,
            |t| meets(t, &nine, 4.5),
        );
    });
}

#[test]
fn supporting_sources_skip_near_neutral() {
    let list = |hexes: &[&str]| -> Vec<Value> { hexes.iter().map(|h| json!(h)).collect() };
    let none = supporting_sources("ec114d", &list(&["ec114d", "342d34", "39373f"]), false).unwrap();
    assert!(none.is_empty(), "{none:?}");
    let list = list(&["9e2b29", "9086a6", "071f33", "673b48", "46362c"]);
    assert_eq!(
        supporting_sources("9e2b29", &list, false).unwrap(),
        ["9086a6", "071f33"]
    );
}

#[test]
fn near_monochrome_falls_back_to_derived() {
    let options = json!({"mode":"dark","companions":["ec114d","342d34","39373f"]});
    let colors = generate("ec114d", &options).unwrap();
    let seed_hue = lch("ec114d").unwrap()[2];
    for role in ["orient2", "orient3"] {
        let [_, c, h] = lch(text(&colors, role).unwrap()).unwrap();
        assert!(hue_distance(h, seed_hue) <= 2.0, "{role} hue {h}");
        assert!(c > 0.05, "{role} chroma {c}");
    }
}

#[test]
fn owner_seeds_spread() {
    let vivid: Vec<(String, [f64; 3])> = OWNER
        .iter()
        .map(|seed| {
            let colors = generate(seed, &json!({"mode":"dark"})).unwrap();
            let v = text(&colors, "primaryVivid").unwrap().to_owned();
            assert!(
                lch(&v).unwrap()[1] >= 0.9 * lch(seed).unwrap()[1],
                "{seed} {v}"
            );
            let lab = lab_from_rgb(rgb(&v).unwrap());
            (v, lab)
        })
        .collect();
    let mut widest: f64 = 0.0;
    for (i, (_, a)) in vivid.iter().enumerate() {
        for (_, b) in &vivid[i + 1..] {
            widest = widest.max(
                a.iter()
                    .zip(b)
                    .map(|(x, y)| (x - y).powi(2))
                    .sum::<f64>()
                    .sqrt(),
            );
        }
    }
    assert!(widest >= 0.12, "widest pair {widest}");
}
