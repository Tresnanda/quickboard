//! Every motion-catalog id maps to presets, and the tables are well formed.

use std::collections::HashSet;

use quickboard_theme::motion::{canonical, exact, sites, Curve};

const CATALOG: &str = include_str!("../../../reference/m0/motion-catalog.md");

/// Ids from the catalog's `#### ID Title` headings.
fn catalog_ids() -> Vec<String> {
    CATALOG
        .lines()
        .filter_map(|l| l.strip_prefix("#### "))
        .filter_map(|rest| rest.split_whitespace().next())
        .filter(|id| {
            id.split_once('-').is_some_and(|(p, n)| {
                p.chars().all(|c| c.is_ascii_uppercase()) && n.chars().all(|c| c.is_ascii_digit())
            })
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_catalog_id_maps_to_a_preset() {
    let ids = catalog_ids();
    assert_eq!(
        ids.len(),
        327,
        "catalog headings changed; update the site tables"
    );
    let missing: Vec<_> = ids
        .iter()
        .filter(|id| sites::site_by_id(id).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "catalog ids without a site: {missing:?}"
    );
    for id in &ids {
        let site = sites::site_by_id(id).unwrap();
        assert!(!site.parts.is_empty(), "{id} has no parts");
    }
}

#[test]
fn site_table_has_no_strays_or_duplicates() {
    let ids: HashSet<String> = catalog_ids().into_iter().collect();
    let mut seen = HashSet::new();
    for site in sites::all() {
        assert!(ids.contains(site.id), "{} is not in the catalog", site.id);
        assert!(seen.insert(site.id), "{} is listed twice", site.id);
    }
    assert_eq!(seen.len(), ids.len());
}

#[test]
fn every_part_uses_listed_presets() {
    let exact_names: HashSet<_> = exact::ALL.iter().map(|p| p.name).collect();
    let canon_names: HashSet<_> = canonical::ALL.iter().map(|c| c.name).collect();
    assert_eq!(
        exact_names.len(),
        exact::ALL.len(),
        "duplicate exact preset name"
    );
    assert_eq!(
        canon_names.len(),
        canonical::ALL.len(),
        "duplicate canonical name"
    );
    for (site, part) in sites::parts() {
        assert!(
            exact_names.contains(part.preset.name),
            "{}: {} not in exact::ALL",
            site.id,
            part.preset.name
        );
        assert_eq!(
            exact::by_name(part.preset.name),
            Some(part.preset),
            "{}: preset value drifted",
            site.id
        );
        assert!(
            canon_names.contains(part.canonical.name),
            "{}: {} not in canonical::ALL",
            site.id,
            part.canonical.name
        );
        assert!(
            part.delay >= 0.0 && part.delay < 2.0,
            "{}: odd delay {}",
            site.id,
            part.delay
        );
    }
}

#[test]
fn every_exact_and_canonical_preset_is_used() {
    let used: HashSet<_> = sites::parts().map(|(_, p)| p.preset.name).collect();
    let unused: Vec<_> = exact::ALL
        .iter()
        .map(|p| p.name)
        .filter(|n| !used.contains(n))
        .collect();
    assert!(unused.is_empty(), "exact presets no site uses: {unused:?}");
    let used: HashSet<_> = sites::parts().map(|(_, p)| p.canonical.name).collect();
    let unused: Vec<_> = canonical::ALL
        .iter()
        .map(|c| c.name)
        .filter(|n| !used.contains(n))
        .collect();
    assert!(
        unused.is_empty(),
        "canonical presets no site uses: {unused:?}"
    );
}

#[test]
fn every_spring_converts_to_a_valid_rune_spring() {
    for p in exact::ALL {
        if let Curve::Spring(spec) = p.curve {
            let r = spec.rune();
            assert!(
                r.duration > 0.0 && r.duration < 10.0,
                "{}: duration {}",
                p.name,
                r.duration
            );
            assert!(
                r.bounce > -1.0 && r.bounce < 1.0,
                "{}: bounce {}",
                p.name,
                r.bounce
            );
            let back = r.physics();
            let s = spec.physics();
            assert!(
                (back.omega() - s.omega()).abs() < 1e-9 && (back.zeta() - s.zeta()).abs() < 1e-9,
                "{}",
                p.name
            );
        }
    }
    for c in canonical::ALL {
        if let Curve::Spring(spec) = c.enter {
            let r = spec.rune();
            assert!(
                r.duration > 0.0 && r.bounce > -1.0 && r.bounce < 1.0,
                "{}",
                c.name
            );
        }
    }
}

#[test]
fn modal_sites_collapse_to_one_canonical_modal() {
    // The four modal springs of v0.2.5 (plus DetailModal's tween) all map to MODAL.
    for id in [
        "SHT-04", "SHT-09", "SHT-20", "SHT-31", "SHT-35", "SHT-37", "SHT-40", "SHT-42", "CMT-02",
    ] {
        let site = sites::site_by_id(id).unwrap();
        assert!(
            site.parts.iter().any(|p| p.canonical.name == "MODAL"),
            "{id}"
        );
    }
    // The three toggle switches map to TOGGLE.
    for id in ["SET-03", "SHT-28", "ONB-33"] {
        let site = sites::site_by_id(id).unwrap();
        assert!(
            site.parts.iter().any(|p| p.canonical.name == "TOGGLE"),
            "{id}"
        );
    }
}

#[test]
fn the_motion_pass_keeps_v025_curves_where_one_preset_flattened_them() {
    // Onboarding's choreography keeps its 0.45–0.52 s ease-outs (FADE's 0.24 s read as "barely
    // animated" on the Mac), the hero springs keep their bounce, and pointer-follow effects keep
    // their own springs.
    for (id, part) in [
        ("ONB-01", 0),
        ("ONB-09", 1),
        ("ONB-10", 0),
        ("ONB-11", 0),
        ("ONB-13", 0),
        ("ONB-26", 0),
        ("BRD-07", 0),
        ("BRD-40", 0),
        ("BRD-42", 0),
    ] {
        let p = &sites::site_by_id(id).unwrap().parts[part];
        assert!(
            p.canonical.keeps_site_curve,
            "{id}.{part}: {}",
            p.canonical.name
        );
    }
    for id in ["ONB-10", "ONB-11"] {
        let p = &sites::site_by_id(id).unwrap().parts[0];
        let Curve::Tween(t) = p.preset.curve else {
            panic!("{id} is a tween")
        };
        assert!(t.duration >= 0.5, "{id}: {}", t.duration);
    }
}
