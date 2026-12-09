// Cvars that work from [SystemSettings] in shipping builds of UE4.26+ and UE5.
// A game can still force its own value from code or a device profile; the UI says so.

pub struct Tweak {
    pub id: &'static str,
    pub group: Group,
    pub title: &'static str,
    pub detail: &'static str,
    pub cvars: &'static [(&'static str, &'static str)],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Clarity,
    Smoothness,
    Sharpness,
}

impl Group {
    pub const ALL: [Group; 3] = [Group::Clarity, Group::Smoothness, Group::Sharpness];

    pub fn title(self) -> &'static str {
        match self {
            Group::Clarity => "Post-processing",
            Group::Smoothness => "Stutter and latency",
            Group::Sharpness => "Sharpness",
        }
    }
}

pub const TWEAKS: &[Tweak] = &[
    Tweak {
        id: "film_grain",
        group: Group::Clarity,
        title: "Remove film grain",
        detail: "Turns off the noise layer some games put over the whole image.",
        cvars: &[("r.FilmGrain", "0"), ("r.Tonemapper.GrainQuantization", "0")],
    },
    Tweak {
        id: "chromatic_aberration",
        group: Group::Clarity,
        title: "Remove chromatic aberration",
        detail: "No more red and blue fringes toward the screen edges.",
        cvars: &[("r.SceneColorFringeQuality", "0")],
    },
    Tweak {
        id: "vignette",
        group: Group::Clarity,
        title: "Remove vignette",
        detail: "Corners stay as bright as the center. Uses the basic tonemapper path.",
        cvars: &[("r.Tonemapper.Quality", "0")],
    },
    Tweak {
        id: "motion_blur",
        group: Group::Clarity,
        title: "Remove motion blur",
        detail: "Camera and object blur when moving fast.",
        cvars: &[("r.MotionBlurQuality", "0"), ("r.MotionBlur.Max", "0")],
    },
    Tweak {
        id: "depth_of_field",
        group: Group::Clarity,
        title: "Remove depth of field",
        detail: "Background and foreground stay in focus. Cutscenes may lose their framing blur.",
        cvars: &[("r.DepthOfFieldQuality", "0")],
    },
    Tweak {
        id: "lens_flare",
        group: Group::Clarity,
        title: "Remove lens flare",
        detail: "Light sources stop drawing flare streaks.",
        cvars: &[("r.LensFlareQuality", "0")],
    },
    Tweak {
        id: "bloom",
        group: Group::Clarity,
        title: "Remove bloom",
        detail: "Bright areas stop glowing. Some games look flat without it.",
        cvars: &[("r.BloomQuality", "0")],
    },
    Tweak {
        id: "pso_cache",
        group: Group::Smoothness,
        title: "Keep compiled shaders on disk",
        detail: "DirectX 12 games reuse pipelines from the last session, so hitches repeat less.",
        cvars: &[("D3D12.PSO.DiskCache", "1"), ("D3D12.PSO.DriverOptimizedDiskCache", "1")],
    },
    Tweak {
        id: "frame_lag",
        group: Group::Smoothness,
        title: "Lower input latency",
        detail: "Stops the render thread running a frame behind. Can cost a few FPS when CPU bound.",
        cvars: &[("r.OneFrameThreadLag", "0")],
    },
    Tweak {
        id: "uncap_fps",
        group: Group::Smoothness,
        title: "Remove engine FPS cap",
        detail: "Only the engine limit. A frame limit in the game's own menu still applies.",
        cvars: &[("t.MaxFPS", "0"), ("r.VSync", "0")],
    },
    Tweak {
        id: "sharpen",
        group: Group::Sharpness,
        title: "Sharpen TAA and TSR output",
        detail: "Counters the soft look of temporal anti-aliasing.",
        cvars: &[("r.Tonemapper.Sharpen", "0.8")],
    },
];

pub fn by_id(id: &str) -> Option<&'static Tweak> {
    TWEAKS.iter().find(|t| t.id == id)
}

/// Cvars for a set of enabled tweaks, in catalog order.
pub fn cvars_for(enabled: &[&str]) -> Vec<(String, String)> {
    TWEAKS
        .iter()
        .filter(|t| enabled.contains(&t.id))
        .flat_map(|t| t.cvars.iter())
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Tweaks whose cvars are all present with their exact values.
pub fn detect(applied: &[(String, String)]) -> Vec<&'static str> {
    TWEAKS
        .iter()
        .filter(|t| {
            t.cvars.iter().all(|(k, v)| {
                applied
                    .iter()
                    .any(|(ak, av)| ak.eq_ignore_ascii_case(k) && av == v)
            })
        })
        .map(|t| t.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_unique_and_no_cvar_shared() {
        let mut ids: Vec<_> = TWEAKS.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), TWEAKS.len());

        let mut cvars: Vec<_> = TWEAKS
            .iter()
            .flat_map(|t| t.cvars.iter().map(|(k, _)| k.to_ascii_lowercase()))
            .collect();
        let total = cvars.len();
        cvars.sort();
        cvars.dedup();
        assert_eq!(cvars.len(), total, "two tweaks write the same cvar");
    }

    #[test]
    fn detect_inverts_cvars_for() {
        let on = ["motion_blur", "sharpen"];
        assert_eq!(detect(&cvars_for(&on)), on);
        assert!(by_id("film_grain").is_some());
    }
}
