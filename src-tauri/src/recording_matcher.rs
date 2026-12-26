fn normalize_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

const VARIANT_MARKERS: &[&str] = &[
    "remix",
    "cover",
    "karaoke",
    "tribute",
    "sped up",
    "slowed",
    "reverb",
    "8d",
    "16d",
    "32d",
    "mashup",
    "bootleg",
    "flip",
    "instrumental",
    "lofi",
    "lo fi",
];

/// Metadata candidate filter. A positive match alone cannot verify recording identity.
pub fn is_strict_recording_match(
    want_title: &str,
    want_artist: &str,
    want_duration_ms: Option<u64>,
    cand_title: &str,
    cand_artist: &str,
    cand_duration_ms: u64,
) -> bool {
    let wt = normalize_text(want_title);
    let wa = normalize_text(want_artist);
    let ct = normalize_text(cand_title);
    let ca = normalize_text(cand_artist);

    if wt.is_empty() || wa.is_empty() || ct.is_empty() || ca.is_empty() {
        return false;
    }
    let title_ok = ct == wt;
    let artist_ok = ca == wa;
    if !title_ok || !artist_ok {
        return false;
    }
    for marker in VARIANT_MARKERS {
        let want_has = wt.contains(marker);
        let cand_has = ct.contains(marker);
        if cand_has && !want_has {
            return false;
        }
    }
    if let Some(wd) = want_duration_ms {
        if wd > 0 {
            let diff = cand_duration_ms.abs_diff(wd);
            if cand_duration_ms == 0 || diff > 3_000 {
                return false;
            }
        }
    }
    true
}
