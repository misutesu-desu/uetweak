// Edits the [SystemSettings] section of a game's Saved Engine.ini.
//
// Everything UETweak writes sits between BEGIN and END inside [SystemSettings], so it can be
// removed again without touching what the player or the game wrote. When the section already
// sets one of our cvars, that line is commented out with OFF_PREFIX instead of left in place:
// a key listed twice in an UE ini is ambiguous, and the original must come back on revert.

pub const BEGIN: &str = "; UETweak begin";
pub const END: &str = "; UETweak end";
const OFF_PREFIX: &str = "; UETweak off: ";
const SECTION: &str = "[SystemSettings]";

fn is_section_header(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('[') && t.ends_with(']')
}

fn is_system_settings(line: &str) -> bool {
    line.trim().eq_ignore_ascii_case(SECTION)
}

fn key_of(line: &str) -> Option<&str> {
    let t = line.trim();
    if t.starts_with(';') || t.starts_with('#') || is_section_header(t) {
        return None;
    }
    let (key, _) = t.split_once('=')?;
    let key = key.trim().trim_start_matches(['+', '-', '.', '!']);
    (!key.is_empty()).then_some(key)
}

fn split_lines(text: &str) -> Vec<String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.lines().map(str::to_owned).collect()
}

fn join_lines(lines: &[String]) -> String {
    let mut out = lines.join("\r\n");
    if !out.is_empty() {
        out.push_str("\r\n");
    }
    out
}

/// The cvars currently inside our block, in file order.
pub fn applied(text: &str) -> Vec<(String, String)> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in split_lines(text) {
        let t = line.trim();
        if t == BEGIN {
            inside = true;
        } else if t == END {
            inside = false;
        } else if inside {
            if let Some((k, v)) = t.split_once('=') {
                out.push((k.trim().to_owned(), v.trim().to_owned()));
            }
        }
    }
    out
}

/// Removes our block and restores lines we commented out.
pub fn remove(text: &str) -> String {
    let mut out = Vec::new();
    let mut inside = false;
    for line in split_lines(text) {
        let t = line.trim();
        if t == BEGIN {
            inside = true;
            continue;
        }
        if t == END {
            inside = false;
            continue;
        }
        if inside {
            continue;
        }
        match t.strip_prefix(OFF_PREFIX) {
            Some(original) => out.push(original.to_owned()),
            None => out.push(line),
        }
    }
    drop_empty_system_settings(&mut out);
    join_lines(&out)
}

// An empty [SystemSettings] header left behind by remove() is only noise in the player's file.
fn drop_empty_system_settings(lines: &mut Vec<String>) {
    let mut i = 0;
    while i < lines.len() {
        if is_system_settings(&lines[i]) {
            let body_end = lines[i + 1..]
                .iter()
                .position(|l| is_section_header(l))
                .map_or(lines.len(), |p| i + 1 + p);
            if lines[i + 1..body_end].iter().all(|l| l.trim().is_empty()) {
                lines.drain(i..body_end);
                continue;
            }
        }
        i += 1;
    }
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
}

/// Returns `text` with our block holding exactly `cvars`. An empty list is the same as remove().
pub fn apply(text: &str, cvars: &[(String, String)]) -> String {
    let clean = remove(text);
    if cvars.is_empty() {
        return clean;
    }
    let mut lines = split_lines(&clean);

    let header = match lines.iter().position(|l| is_system_settings(l)) {
        Some(i) => i,
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(SECTION.to_owned());
            lines.len() - 1
        }
    };
    let body_end = lines[header + 1..]
        .iter()
        .position(|l| is_section_header(l))
        .map_or(lines.len(), |p| header + 1 + p);

    for line in &mut lines[header + 1..body_end] {
        let Some(key) = key_of(line) else { continue };
        if cvars.iter().any(|(k, _)| k.eq_ignore_ascii_case(key)) {
            *line = format!("{OFF_PREFIX}{line}");
        }
    }

    let block = std::iter::once(BEGIN.to_owned())
        .chain(cvars.iter().map(|(k, v)| format!("{k}={v}")))
        .chain(std::iter::once(END.to_owned()));
    lines.splice(header + 1..header + 1, block);
    join_lines(&lines)
}

/// True when the text holds nothing worth keeping, so the file can be deleted on revert.
pub fn is_blank(text: &str) -> bool {
    split_lines(text).iter().all(|l| l.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cv(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn creates_section_in_empty_file() {
        let out = apply("", &cv(&[("r.FilmGrain", "0")]));
        assert_eq!(out, "[SystemSettings]\r\n; UETweak begin\r\nr.FilmGrain=0\r\n; UETweak end\r\n");
    }

    #[test]
    fn keeps_other_sections_and_round_trips() {
        let original = "[Core.System]\r\nPaths=../../Content\r\n\r\n[/Script/Engine.Engine]\r\nbSmoothFrameRate=True\r\n";
        let applied_text = apply(original, &cv(&[("r.MotionBlurQuality", "0")]));
        assert!(applied_text.starts_with(original));
        assert_eq!(applied(&applied_text), cv(&[("r.MotionBlurQuality", "0")]));
        assert_eq!(remove(&applied_text), original);
    }

    #[test]
    fn comments_out_conflicting_keys_and_restores_them() {
        let original = "[SystemSettings]\r\nr.MotionBlurQuality=4\r\nr.Tonemapper.Sharpen=1\r\n\r\n[Other]\r\nx=1\r\n";
        let out = apply(original, &cv(&[("r.motionblurquality", "0")]));
        assert!(out.contains("; UETweak off: r.MotionBlurQuality=4"));
        assert!(out.contains("\r\nr.Tonemapper.Sharpen=1\r\n"));
        let block_pos = out.find(BEGIN).unwrap();
        assert!(block_pos < out.find("[Other]").unwrap());
        assert_eq!(remove(&out), original);
    }

    #[test]
    fn reapplying_replaces_block_instead_of_stacking() {
        let once = apply("", &cv(&[("r.FilmGrain", "0")]));
        let twice = apply(&once, &cv(&[("r.DepthOfFieldQuality", "0")]));
        assert_eq!(twice.matches(BEGIN).count(), 1);
        assert_eq!(applied(&twice), cv(&[("r.DepthOfFieldQuality", "0")]));
    }

    #[test]
    fn remove_drops_section_we_created() {
        let out = apply("[Core.System]\r\nx=1\r\n", &cv(&[("r.FilmGrain", "0")]));
        assert_eq!(remove(&out), "[Core.System]\r\nx=1\r\n");
        assert!(is_blank(&remove(&apply("", &cv(&[("a", "1")])))));
    }

    #[test]
    fn handles_bom_and_lf_files() {
        let out = apply("\u{feff}[SystemSettings]\nr.FilmGrain=1\n", &cv(&[("r.FilmGrain", "0")]));
        assert!(!out.starts_with('\u{feff}'));
        assert_eq!(remove(&out), "[SystemSettings]\r\nr.FilmGrain=1\r\n");
    }
}
